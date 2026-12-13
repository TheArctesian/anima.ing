/* eslint-disable */
/** Internal type. DO NOT USE DIRECTLY. */
type Exact<T extends { [key: string]: unknown }> = { [K in keyof T]: T[K] };
/** Internal type. DO NOT USE DIRECTLY. */
export type Incremental<T> = T | { [P in keyof T]?: P extends ' $fragmentName' | '__typename' ? T[P] : never };
import type { TypedDocumentNode as DocumentNode } from '@graphql-typed-document-node/core';
/** RA-020. TELNET joins when Telnet exists. */
export type AccessWarning =
  | 'IGNORED_CERTIFICATE'
  | 'RDP_SECURITY'
  | 'UNENCRYPTED_VNC';

/** Who did a recorded action: USER a person, AGENT an AI agent, HUB the code of Anima (LOG-012). */
export type ActorKind =
  | 'AGENT'
  | 'HUB'
  | 'USER';

/** What an adopted_apply does to a Compose project that the owner adopted at the machine. There is no down (K10 Section 6.4.7). */
export type AdoptedAction =
  | 'RESTART'
  | 'STOP'
  | 'UP';

export type AdoptedApplyInput = {
  action: AdoptedAction;
  deviceId: string;
  /** A Compose project name; never one that starts with anima-. */
  project: string;
  /** Gets the newest images (R-232). Allowed only with UP. */
  pull?: boolean;
};

export type AgentSessionReadState =
  | 'GONE'
  | 'NODE_DOWN'
  | 'NOT_SHARED'
  | 'READ'
  | 'UNAVAILABLE';

export type AgentSessionStartInput = {
  /** The mode of THR-033. Absent: the first mode of THR-033. The ceiling that the owner set at the machine still applies (K10 Section 6.5 A). */
  access?: string | null | undefined;
  /** NEW (R-800). True: the hub picks the least busy machine that can take this start, the hub and the nodes as equals (THR-291). With device or folder, VALIDATION. No machine: UNAVAILABLE with the sentence "No machine can take this session now." */
  anyDevice?: boolean;
  /** An imported reference to continue (THR-288). Its node and program must be device and program. Person only (OD-THR149 A). */
  continues?: string | null | undefined;
  /** The node. Null means the hub (OD-THR151 A), or any device when anyDevice is true. */
  device?: string | null | undefined;
  /** The folder on the node. Absent: the hub takes the one fresh offer of agentThreadStartTargets for this node, program and project; none or more than one is VALIDATION. Must be absent on the hub: the hub makes a worktree (THR-271). */
  folder?: string | null | undefined;
  /** True when the person or the tool saw the warning of THR-290 about the load of a small hub. Must be true for a start on the hub when Bot.hubLoadWarning would be true, or VALIDATION. */
  hubLoad?: boolean;
  /** A UUID that the caller makes once for one start and keeps for each retry (K10 Section 6.5 B). */
  launch: string;
  program: AgentThreadLaunchProgram;
  /** The repository of the project, host/owner/name (the K8 repository rule). */
  project: string;
  prompt: string;
};

/** PERMITTED: the switch at the machine permits it (OD-THR145). OFF: it does not. UNSUPPORTED: Claude Code on macOS (the Keychain), or a daemon of the system unit. */
export type AgentSignInCopy =
  | 'OFF'
  | 'PERMITTED'
  | 'UNSUPPORTED';

/** From the status command of the program (BOT-022). */
export type AgentSignInState =
  | 'SIGNED_IN'
  | 'SIGNED_OUT'
  | 'UNKNOWN';

/** The AI agent program a session comes from (AIS-018). */
export type AgentSource =
  | 'CLAUDE_CODE'
  | 'CODEX';

export type AgentThreadAction =
  | 'answer'
  | 'prompt'
  | 'stop';

export type AgentThreadAnswerInput = {
  answer: AgentThreadAnswerPayload;
  command: string;
  process: string;
  request: string;
  revision: number;
  thread: string;
};

export type AgentThreadAnswerPayload = {
  answers?: Array<AgentThreadQuestionAnswer> | null | undefined;
  decision?: AgentThreadDecision | null | undefined;
  kind: AgentThreadRequestKind;
  selector?: string | null | undefined;
};

export type AgentThreadAnswerValue = {
  id?: string | null | undefined;
  kind: AgentThreadValueKind;
  text?: string | null | undefined;
};

export type AgentThreadBinding =
  | 'bound'
  | 'unavailable'
  | 'waiting';

export type AgentThreadCommandState =
  | 'delivered'
  | 'expired'
  | 'recorded'
  | 'refused'
  | 'retired'
  | 'waiting';

export type AgentThreadDecision =
  | 'allow_once'
  | 'allow_session'
  | 'decline';

export type AgentThreadLaunchProgram =
  | 'claude_code'
  | 'codex';

export type AgentThreadLaunchState =
  | 'claimed'
  | 'expired'
  | 'failed'
  | 'queued'
  | 'reconciling'
  | 'refused'
  | 'retired'
  | 'started'
  | 'stopped';

export type AgentThreadPromptInput = {
  command: string;
  prompt: string;
  thread: string;
};

export type AgentThreadQuestionAnswer = {
  key: string;
  values: Array<AgentThreadAnswerValue>;
};

export type AgentThreadRequestKind =
  | 'approval'
  | 'question';

export type AgentThreadStartInput = {
  access: string;
  device: string;
  folder: string;
  launch: string;
  program: AgentThreadLaunchProgram;
  project: string;
  prompt: string;
};

export type AgentThreadStopInput = {
  command: string;
  /** A stop by the thread alone (R-773): the hub takes the one target of this kind from the live offer of the thread, so the caller needs no process ID. With no live offer, or no such target, the stop is refused with target_stale. */
  kind?: AgentThreadStopKind | null | undefined;
  /** The exact target of the control offer of agentThreadControl. Exactly one of target and kind; both or neither is VALIDATION. */
  target?: AgentThreadStopTargetInput | null | undefined;
  thread: string;
};

export type AgentThreadStopKind =
  | 'end'
  | 'interrupt';

export type AgentThreadStopTargetInput = {
  kind: AgentThreadStopKind;
  process: string;
  turn?: string | null | undefined;
};

export type AgentThreadValueKind =
  | 'choice'
  | 'free_text';

/** Which use agentUsage sums. Each part narrows the rows; null parts admit all. */
export type AgentUsageFilter = {
  deviceId?: string | null | undefined;
  /** The first UTC day, YYYY-MM-DD. Default: 29 days before lastDay. */
  firstDay?: string | null | undefined;
  /** The last UTC day, YYYY-MM-DD, included. Default: today (UTC, by the hub's clock). */
  lastDay?: string | null | undefined;
  /** host/owner/name, exactly as the daemon sends it (K8 Section 4). */
  repository?: string | null | undefined;
  source?: AgentSource | null | undefined;
};

/** What a device's daemon can read of the sessions of the AI agent programs, as it sent last (AIS-024). */
export type AgentUsageState =
  /** It reads the session files of its user. */
  | 'READING'
  /** It runs as the systemd system unit: This daemon runs as a system unit and cannot see the sessions of a user. */
  | 'SYSTEM_UNIT'
  /** The operator turned the function off on the device, or its settings file cannot be read. */
  | 'TURNED_OFF';

export type ApiKeyInput = {
  applicationConfiguration?: Array<ApplicationConfigurationScopeInput> | null | undefined;
  /** Exact verified applications and machines for an opted-in agent key (H82). */
  applicationHistory?: Array<ApplicationHistoryScopeInput> | null | undefined;
  deviceThresholdScope?: DeviceThresholdScopeInput | null | undefined;
  /** Required; at most one year from now (D-23). */
  expiresAt: string;
  /** Required; it cannot change later (operator, 2026-11-13, LOG-012 to LOG-020; ruling number to be assigned) (LOG-015). */
  madeFor: MadeFor;
  name: string;
  /** None when left out. VALIDATION on `permissions` when the scope is READ (R-335). */
  permissions?: Array<KeyPermission>;
  scope: TokenScope;
};

export type ApplicationApplyInput = {
  applicationId?: string | null | undefined;
  composeFile: string;
  deviceId: string;
  environmentFile?: string | null | undefined;
  keepPrevious?: boolean;
  pull?: boolean;
};

export type ApplicationConfigurationScopeInput = {
  applicationId: string;
  deviceId: string;
  expiresAt: string;
};

/**
 * What the hub does when the followed branch of an application source moves (task H23, R-760): PINNED, the
 * application stays at its commit; REVIEW, a newer commit waits as pending until the operator applies it; AUTO, a newer
 * commit that passes each check is applied by itself. AUTO is off by default: anyone who can push to the branch then
 * chooses what the machine runs, within its rules.
 */
export type ApplicationFollow =
  | 'AUTO'
  | 'PINNED'
  | 'REVIEW';

export type ApplicationHistoryScopeInput = {
  applicationId: string;
  deviceId: string;
  expiresAt: string;
};

export type ApplicationRemoveInput = {
  applicationId: string;
  /** Also remove the images that were pulled for the application and that no container uses. */
  images?: boolean;
  /** Also delete the named volumes and the bind folders of the application. The machine refuses it unless its setting "The hub may delete volumes" is on. */
  volumes?: boolean;
};

/** Who may reach a route (Section 16.7, OD-HOST-49). */
export type ApplicationRouteAccess =
  /** Only the nodes of the network of Anima (each device, machine and container on it), on the address of the hub on that network. */
  | 'PRIVATE'
  /** The internet. */
  | 'PUBLIC';

/** What a person gives to add a name to an application. Each route of an application goes to one device. */
export type ApplicationRouteInput = {
  /** A new route is private unless the person makes it public (Section 16.4). */
  access?: ApplicationRouteAccess;
  applicationId: string;
  deviceId: string;
  kind?: ApplicationRouteKind;
  /** The port of the hub of a stream: in the range that the operator set (ANIMA_ROUTES_STREAM_PORTS), never below 1024, never a port of Anima, the link, WireGuard or PostgreSQL. Only for a stream. */
  listenPort?: number | null | undefined;
  /** A DNS name: never the name of the hub or below it, never at or below a domain that holds a cookie of a hub, never a wildcard. */
  name: string;
  /** The port of the application; needed by each kind but REDIRECT, which has none. Never a port of a session, of Anima, of the engine of the containers, of a database or of metrics. The route serves only when the hub's record of the application names this device and this port. */
  port?: number | null | undefined;
  /** The protocol of a stream: needed for a public stream, one with its own sign-in and TLS (imaps, pop3s, smtps, ldaps, xmpps over TCP; openvpn, wireguard over UDP). The usual port of the protocol is a hint; the hub never opens a port by itself. */
  protocol?: string | null | undefined;
  /** The one https:// address of a REDIRECT: a host name, an optional port and path; nothing of a request is added to it. */
  redirectTo?: string | null | undefined;
};

/** What a route carries (HOST-050, task H40; Section 16 of hosted-applications-stage-2.md). */
export type ApplicationRouteKind =
  /** A proven name that answers 301 (GET, HEAD) or 308 with one fixed https:// address; it reaches no machine. */
  | 'REDIRECT'
  /** A port of the hub (listenPort) to the port of the application over TCP, with no TLS of the hub and no look inside. Never on a hosted hub until the door has an address for each hub (OD-HOST-47). */
  | 'TCP_STREAM'
  /** The same over UDP, only to a machine that the hub reaches on its own network, never through the link (OD-HOST-48). */
  | 'UDP_STREAM'
  /** HTTPS by name to the port of the application (Section 12). */
  | 'WEB';

/** Whether the name of a route is proven to belong to this hub (Section 12.4 of hosted-applications-stage-2.md). A proven name is LOST only after 3 failed reads in a row. */
export type ApplicationRouteProof =
  | 'LOST'
  | 'PROVEN'
  | 'WAITING';

/** What a route waits for before it serves, in the order the hub checks. */
export type ApplicationRouteWait =
  /** The hub has no record of the application that names this device and this port and no socket of the engine (task H6). The hub keeps no such record yet: no route serves in this version. */
  | 'APPLICATION_RECORD'
  /** The route has no certificate that is valid now. A stream has no TLS of the hub and never waits for it. */
  | 'CERTIFICATE'
  /** The second consent at the machine (OD-HOST-43). Nothing can give it yet: no route serves in this version. */
  | 'MACHINE_CONSENT'
  /** The name is not proven, or it was lost. */
  | 'PROOF';

export type ApplicationSourceInput = {
  /** The application ID of a previous apply, to update that application. */
  applicationId?: string | null | undefined;
  deviceId: string;
  /** Only from the operator: the hub never reads an environment file from the repository. */
  environmentFile?: string | null | undefined;
  follow?: ApplicationFollow;
  keepPrevious?: boolean;
  path: string;
  pull?: boolean;
  /** A branch, read as the commit at its head, or a commit of 40 hexadecimal digits. */
  ref: string;
  /** ProjectRepository.id: access READY and not gone. */
  repository: string;
};

/** What an item of the work of an application did (HOST-036). An apply is UPDATE when the application was installed when it was queued, else INSTALL. */
export type ApplicationWorkKind =
  | 'INSTALL'
  | 'REMOVE'
  | 'UPDATE';

export type AppriseMode =
  | 'CONFIG_KEY'
  | 'STATELESS_URLS';

export type AppriseSettingsInput = {
  key?: string | null | undefined;
  mode?: AppriseMode | null | undefined;
  server: string;
  tags?: Array<string> | null | undefined;
  urls?: Array<string> | null | undefined;
};

export type BasicAuthInput = {
  password: string;
  username: string;
};

export type BatteryState =
  | 'CHARGING'
  | 'DISCHARGING'
  | 'FULL'
  /** On mains, not charged. */
  | 'NOT_CHARGING'
  | 'UNKNOWN';

/** The events of OD-THR129 (R-765). */
export type BotEventKind =
  /** A workflow run that failed on a branch of the repository, not of a fork. */
  | 'FAILED_WORKFLOW_RUN'
  /** NEW (R-804). An issue opened in the repository by an account of 'Who may ask' (THR-294). */
  | 'ISSUE_OPENED'
  /** The label with the name of the bot on an issue or a pull request, by an account of 'Who may ask'. */
  | 'LABEL'
  /** The handle in a comment of an issue or a pull request, by an account of 'Who may ask'. */
  | 'MENTION'
  /** NEW (R-804). A pull request opened in the repository by an account of 'Who may ask', not from a fork (THR-294). */
  | 'PULL_REQUEST_OPENED';

/** NEW (R-800). One file of the source, by its path relative to the folder that the person chose. At most 200 files, 256 KiB each and 900 KiB in all, so that the request stays under the 1 MiB limit of the hub, else VALIDATION. The hub never stores it and no log holds it (THR-280). */
export type BotImportFile = {
  path: string;
  text: string;
};

/** NEW (R-800). Give files, or repositoryId, or link: one of them, else VALIDATION. */
export type BotImportInput = {
  files?: Array<BotImportFile>;
  /** A file or folder of a repository that the GitHub App of the hub can read: https://github.com/<owner>/<repo>/blob|tree/<ref>/<path>. Any other address is VALIDATION; the hub fetches no other host. For an API key, the path must be the agent folder of the source (.claude/agents, .codex/agents, .github/workflows, .grok/agents, .github/agents, .opencode/agents, at the root or under a folder) or a file of the source directly in it; for HERMES, OPENCLAW and ORCA a folder or one of their fixed files (SOUL.md, IDENTITY.md, cron/jobs.json, dev.orca.bot-sharing/bot.json); for ANIMA none. Else FORBIDDEN (R-842). */
  link?: string | null | undefined;
  /** The hub reads .github/workflows/ (GITHUB_WORKFLOW) or the agent folder of the source at the default branch through its GitHub App. FORBIDDEN for an API key with ANIMA (R-842). */
  repositoryId?: string | null | undefined;
  source: BotImportSource;
};

/** NEW (R-800). The app that wrote the definitions (THR-292). */
export type BotImportSource =
  /** An Anima bot file of botExport (anima.bot/1). */
  | 'ANIMA'
  /** Markdown with frontmatter in .claude/agents/. */
  | 'CLAUDE_CODE_AGENT'
  /** TOML in .codex/agents/. */
  | 'CODEX_AGENT'
  /** Markdown with frontmatter in .github/agents/ (*.agent.md). */
  | 'COPILOT_AGENT'
  /** A workflow of GitHub Actions that runs claude-code-action or codex-action. */
  | 'GITHUB_WORKFLOW'
  /** Markdown with frontmatter in .grok/agents/. */
  | 'GROK_AGENT'
  /** A profile of Hermes Agent: SOUL.md and cron/jobs.json. */
  | 'HERMES'
  /** An OpenClaw workspace: SOUL.md, IDENTITY.md and cron/jobs.json. */
  | 'OPENCLAW'
  /** Markdown with frontmatter in .opencode/agents/. */
  | 'OPENCODE_AGENT'
  /** A bot package of Orca: dev.orca.bot-sharing/bot.json and SOUL.md. */
  | 'ORCA';

/** The whole definition of a bot. makeBot and changeBot take the same input. */
export type BotInput = {
  /** NEW (R-800). True: any device (THR-291). With a place, VALIDATION. */
  anyDevice?: boolean;
  events?: Array<BotEventKind>;
  instructions: string;
  name: string;
  /** Null: the hub (THR-264), or any device when anyDevice is true. */
  place?: BotPlaceInput | null | undefined;
  program: AgentThreadLaunchProgram;
  projectId: string;
  /** A repository of the project (OD-THR143). */
  repositoryId: string;
  schedule?: BotScheduleInput | null | undefined;
  workers: number;
};

/** A node and its folder. The folder must be a folder that the node offered for this program and this repository (agentThreadStartTargets, also an offer that expired). */
export type BotPlaceInput = {
  deviceId: string;
  folder: string;
};

/** Why a bot waits or is broken, and why a trigger waited, was skipped or was refused. Fixed words; never text of a run or of GitHub. */
export type BotReason =
  /** Skipped: a run of the bot is still active (THR-266). */
  | 'ACTIVE_RUN'
  /** WAITING: a limit of THR-114 is full (THR-283). */
  | 'CAP'
  /** Refused: the issue or comment of the event was edited or deleted after the gate read it (TH198 finding 2, R-778). */
  | 'EDITED'
  /** Refused: the failed run is on a branch of a fork (OD-THR129). */
  | 'FORK'
  /** BROKEN: the hub holds no copy of the sign-in of the program (THR-264). */
  | 'HUB_SIGN_IN_MISSING'
  /** BROKEN: the hub could not install the program (THR-290). */
  | 'INSTALL_FAILED'
  /** WAITING: the account of the program is Limited (THR-276, OD-THR135). */
  | 'LIMITED'
  /** WAITING: the node is down (THR-265). */
  | 'NODE_DOWN'
  /** BROKEN: the terms of the program are not confirmed on the node (BOT-038, THR-233). */
  | 'NODE_TERMS_NOT_CONFIRMED'
  /** Refused: the account of the event is not on 'Who may ask' (THR-268). */
  | 'NOT_ON_LIST'
  /** BROKEN: the program is not signed in on the node (BOT-022). */
  | 'NOT_SIGNED_IN'
  /** NEW (R-800). WAITING: the bot runs on any device, and no machine can take the run now (THR-291). The trigger waits as a trigger of NODE_DOWN waits. */
  | 'NO_MACHINE'
  /** Skipped: the bot is paused (THR-279). */
  | 'PAUSED'
  /** Refused: the bot holds 20 pending events, or its 1 pending time (THR-265). */
  | 'PENDING_FULL'
  /** BROKEN: the program is not installed on the node (BOT-022). */
  | 'PROGRAM_MISSING'
  /** BROKEN: the repository is gone or not connected (PRJ-032). */
  | 'REPOSITORY_GONE'
  /** WAITING: the bot is ready, but the runner of its place cannot start a run yet (THR-265, R-769). The event waits for the runner. */
  | 'RUNNER_NOT_READY'
  /** WAITING: confirmBotTerms is needed (THR-273), also after each change of the bot. */
  | 'TERMS_NOT_CONFIRMED'
  /** BROKEN: 'Threads may start here' is off, or the folder is not in its list (TH33, OD-THR133). */
  | 'THREADS_OFF'
  /** Refused: the trigger waited 24 hours (THR-265). */
  | 'WAITED_TOO_LONG'
  /** BROKEN: 'takes work' is off on the node (USE-004, OD-THR133). */
  | 'WORK_OFF';

/** Give time and days, or everyHours: not both. */
export type BotScheduleInput = {
  days?: Array<BotWeekday> | null | undefined;
  everyHours?: number | null | undefined;
  time?: string | null | undefined;
  timeZone: string;
};

/** The state of a bot (THR-284). */
export type BotState =
  | 'ACTIVE'
  /** No run can start until the person fixes the reason. */
  | 'BROKEN'
  | 'PAUSED'
  /** A trigger waits: see reason. */
  | 'WAITING';

/** ISSUE_OPENED and PULL_REQUEST_OPENED: NEW (R-804, THR-294). */
export type BotTriggerKind =
  | 'FAILED_WORKFLOW_RUN'
  | 'ISSUE_OPENED'
  | 'LABEL'
  | 'MANUAL'
  | 'MENTION'
  | 'PULL_REQUEST_OPENED'
  | 'SCHEDULE';

export type BotTriggerOutcome =
  | 'REFUSED'
  | 'SKIPPED'
  | 'STARTED'
  | 'WAITING';

export type BotWeekday =
  | 'FRIDAY'
  | 'MONDAY'
  | 'SATURDAY'
  | 'SUNDAY'
  | 'THURSDAY'
  | 'TUESDAY'
  | 'WEDNESDAY';

/** Whether the hub can reach the VPN broker on the VPS (VP-7, BD-15). */
export type BrokerState =
  /** The last call failed or its reply was unreadable. */
  | 'FAILED'
  /** The socket is not there: the broker is not installed on the VPS. */
  | 'NOT_INSTALLED'
  /** ANIMA_VPN_BROKER is not set. */
  | 'NOT_SET'
  | 'READY';

export type BuildFileInput = {
  name: string;
  /** 64 hex digits. */
  sha256: string;
  /** In bytes. */
  size: number;
};

/** Section 3.10.1 says which changes are permitted (BLD-010). */
export type BuildJobState =
  | 'BUILDING'
  | 'CANCELLED'
  | 'CLAIMED'
  | 'FAILED'
  | 'PUBLISHED'
  | 'QUEUED'
  | 'UPLOADING';

/** A recipe that queueProjectBuild can queue (R-809). */
export type BuildRecipe =
  /** The steps of the release builder (PRO-032), with the repository as a parameter (PRO-034). It gives back no file and is not a release. */
  | 'DESKTOP_RELEASE';

/** What a release is built for (BLD-001, BLD-003). */
export type BuildTarget =
  /** An app and a DMG, built on macOS on aarch64. */
  | 'DARWIN_UNIVERSAL'
  /** An AppImage, built on Linux on x86_64. */
  | 'LINUX_X86_64'
  | 'WINDOWS_X86_64';

/** As Tauri names it. */
export type BuilderArch =
  | 'AARCH64'
  | 'X86_64';

export type BuilderOs =
  | 'LINUX'
  | 'MACOS'
  | 'WINDOWS';

export type BuilderPlatformInput = {
  arch: BuilderArch;
  os: BuilderOs;
};

/** What a person may do with an entry of the catalogue (OD-HOST-54). SHELL: who reaches it is root in a container (a desktop in a browser, a code editor): it needs a credential that the machine makes at the install, only a person installs it, and it gets no public route. */
export type CatalogueEntryClass =
  | 'APPLICATION'
  | 'SHELL';

/** What an entry of the catalogue installs (R-216). DATABASE: a database server for the applications of the machine. */
export type CatalogueEntryKind =
  | 'APPLICATION'
  | 'DATABASE';

/** Why the hub does not install an entry of the catalogue (task H38). NOT_LISTED: the catalogue lists no entry with this identifier. ENGINE_SOCKET: the entry needs the socket of the container engine (R-247). SHELL_NEEDS_PERSON: the entry is a shell, which only a person signed in to the Anima app in a web browser installs (a browser token), never the anima command, the desktop app or another login token, an API key or an agent (OD-HOST-54, SF-252). GENERATED_NEEDS_DIGEST: the entry is generated from the data of a publisher, and the request does not name the digest of its image (OD-HOST-50). GENERATED_NOT_TESTED: the entry is generated, the request is not from the Anima app in a web browser, and no test on a machine passed with the image of the entry (SF-252). INSTALL_NOT_BUILT: the entry is a database server or needs a database on the machine, which task H6 of the hosted applications plan adds and which is not built. */
export type CatalogueInstallRefusal =
  | 'ENGINE_SOCKET'
  | 'GENERATED_NEEDS_DIGEST'
  | 'GENERATED_NOT_TESTED'
  | 'INSTALL_NOT_BUILT'
  | 'NOT_LISTED'
  | 'SHELL_NEEDS_PERSON';

/** A need of an entry beyond the default rules of a Compose file (HOST-047). NETWORK_PORT: a port on each address of the machine, which needs the setting Open to the network at the machine (R-229). ENGINE_SOCKET: the socket of the container engine; such an entry is never installed (R-247). HOST_NETWORK and DEVICE: no rule permits them yet. */
export type CatalogueMarkKind =
  | 'DEVICE'
  | 'ENGINE_SOCKET'
  | 'HOST_NETWORK'
  | 'NETWORK_PORT';

/** The kind of an optional part of an entry. DEVICE: a device of the machine below /dev/. */
export type CatalogueOptionalPartKind =
  | 'DEVICE';

export type CatalogueOverrideAdmissionReason =
  | 'CAPACITY'
  | 'CHECK_EXPIRED'
  | 'HOST_PORT_IN_USE'
  | 'INVENTORY_INCOMPLETE'
  | 'MANAGEMENT_DISABLED'
  | 'NETWORK_GRANT_REQUIRED'
  | 'POLICY_CHANGED'
  | 'PROBE_FAILED'
  | 'PROJECT_EXISTS'
  | 'STALE_REPORT'
  | 'UNSUPPORTED_MACHINE';

export type CatalogueOverrideAdmissionState =
  | 'CHECKED'
  | 'CHECKING'
  | 'NOT_CHECKED'
  | 'REFUSED'
  | 'UNAVAILABLE';

export type CatalogueOverrideApprovalInput = {
  id: string;
  planDigest: string;
  revision: number;
  totpCode: string;
};

export type CatalogueOverrideBindScope =
  | 'LOOPBACK_IPV4';

export type CatalogueOverrideChangeInput = {
  slot: string;
  value: CatalogueOverrideValueInput;
};

export type CatalogueOverrideHealth =
  | 'HEALTHY'
  | 'NO_CHECK'
  | 'UNHEALTHY'
  | 'UNKNOWN';

export type CatalogueOverrideKind =
  | 'ENVIRONMENT_BOOLEAN'
  | 'ENVIRONMENT_CHOICE'
  | 'ENVIRONMENT_INTEGER'
  | 'PUBLISHED_PORT';

export type CatalogueOverrideOutcome =
  | 'APPLY_FAILED'
  | 'CHECK_EXPIRED'
  | 'ENGINE_START_REFUSED'
  | 'FILE_MISMATCH'
  | 'HOST_PORT_IN_USE'
  | 'OUTCOME_UNCONFIRMED'
  | 'POLICY_CHANGED'
  | 'PROJECT_EXISTS';

export type CatalogueOverridePortProtocol =
  | 'TCP';

export type CatalogueOverridePreparationInput = {
  idempotencyKey: string;
  planDigest: string;
  proposal: CatalogueOverrideProposalInput;
};

export type CatalogueOverrideProposalInput = {
  changes: Array<CatalogueOverrideChangeInput>;
  deviceId: string;
  entryId: string;
  recipeRevision: string;
};

export type CatalogueOverrideRequestState =
  | 'EXPIRED'
  | 'PENDING_REVIEW'
  | 'QUEUED';

export type CatalogueOverrideValueInput =
  {   environmentBoolean: boolean; environmentChoice?: never; environmentInteger?: never; publishedPort?: never; }
  |  { environmentBoolean?: never;   environmentChoice: string; environmentInteger?: never; publishedPort?: never; }
  |  { environmentBoolean?: never; environmentChoice?: never;   environmentInteger: number; publishedPort?: never; }
  |  { environmentBoolean?: never; environmentChoice?: never; environmentInteger?: never;   publishedPort: number; };

/** The tier of an entry of the catalogue (OD-HOST-50). TESTED: tier 1, written and checked by the Anima project. GENERATED: tier 2, generated from the data of a publisher and not tested by Anima. Tier 3 is installed at the machine and is not an entry. */
export type CatalogueTier =
  | 'GENERATED'
  | 'TESTED';

export type ChannelKind =
  | 'APPRISE'
  | 'EMAIL'
  | 'MOBILE'
  | 'NTFY'
  | 'WEBHOOK';

export type ChannelSettingsInput =
  {   apprise: AppriseSettingsInput; email?: never; mobile?: never; ntfy?: never; webhook?: never; }
  |  { apprise?: never;   email: EmailSettingsInput; mobile?: never; ntfy?: never; webhook?: never; }
  |  { apprise?: never; email?: never;   mobile: MobileRelayInput; ntfy?: never; webhook?: never; }
  |  { apprise?: never; email?: never; mobile?: never;   ntfy: NtfySettingsInput; webhook?: never; }
  |  { apprise?: never; email?: never; mobile?: never; ntfy?: never;   webhook: WebhookSettingsInput; };

export type CheckConfigInput =
  {   dns: DnsConfigInput; docker?: never; domainExpiry?: never; group?: never; http?: never; icmp?: never; push?: never; snmp?: never; systemd?: never; tailscalePing?: never; tcp?: never; tls?: never; }
  |  { dns?: never;   docker: DockerConfigInput; domainExpiry?: never; group?: never; http?: never; icmp?: never; push?: never; snmp?: never; systemd?: never; tailscalePing?: never; tcp?: never; tls?: never; }
  |  { dns?: never; docker?: never;   domainExpiry: DomainExpiryConfigInput; group?: never; http?: never; icmp?: never; push?: never; snmp?: never; systemd?: never; tailscalePing?: never; tcp?: never; tls?: never; }
  |  { dns?: never; docker?: never; domainExpiry?: never;   group: GroupConfigInput; http?: never; icmp?: never; push?: never; snmp?: never; systemd?: never; tailscalePing?: never; tcp?: never; tls?: never; }
  |  { dns?: never; docker?: never; domainExpiry?: never; group?: never;   http: HttpConfigInput; icmp?: never; push?: never; snmp?: never; systemd?: never; tailscalePing?: never; tcp?: never; tls?: never; }
  |  { dns?: never; docker?: never; domainExpiry?: never; group?: never; http?: never;   icmp: IcmpConfigInput; push?: never; snmp?: never; systemd?: never; tailscalePing?: never; tcp?: never; tls?: never; }
  |  { dns?: never; docker?: never; domainExpiry?: never; group?: never; http?: never; icmp?: never;   push: boolean; snmp?: never; systemd?: never; tailscalePing?: never; tcp?: never; tls?: never; }
  |  { dns?: never; docker?: never; domainExpiry?: never; group?: never; http?: never; icmp?: never; push?: never;   snmp: SnmpConfigInput; systemd?: never; tailscalePing?: never; tcp?: never; tls?: never; }
  |  { dns?: never; docker?: never; domainExpiry?: never; group?: never; http?: never; icmp?: never; push?: never; snmp?: never;   systemd: SystemdConfigInput; tailscalePing?: never; tcp?: never; tls?: never; }
  |  { dns?: never; docker?: never; domainExpiry?: never; group?: never; http?: never; icmp?: never; push?: never; snmp?: never; systemd?: never;   tailscalePing: TailscalePingConfigInput; tcp?: never; tls?: never; }
  |  { dns?: never; docker?: never; domainExpiry?: never; group?: never; http?: never; icmp?: never; push?: never; snmp?: never; systemd?: never; tailscalePing?: never;   tcp: TcpConfigInput; tls?: never; }
  |  { dns?: never; docker?: never; domainExpiry?: never; group?: never; http?: never; icmp?: never; push?: never; snmp?: never; systemd?: never; tailscalePing?: never; tcp?: never;   tls: TlsConfigInput; };

export type CheckDefaultsInput = {
  degradedThresholdMs: number;
  intervalSeconds: number;
  retries: number;
  retryIntervalSeconds: number;
};

export type CheckNotificationsInput = {
  channelIds: Array<string>;
  /** Send again after each N Down heartbeats, 0..1000; 0: never (NOT-005). */
  resendEveryBeats?: number | null | undefined;
};

/** Identifiers are fixed forever (CHK-009). */
export type CheckType =
  | 'DNS'
  | 'DOCKER'
  | 'DOMAIN_EXPIRY'
  | 'GROUP'
  | 'HTTP'
  | 'ICMP'
  | 'PUSH'
  | 'SNMP'
  | 'SYSTEMD'
  | 'TAILSCALE_PING'
  | 'TCP'
  | 'TLS';

export type ChecksState =
  | 'FAILED'
  | 'NONE'
  | 'PASSED'
  | 'PENDING';

export type CodeEntryKind =
  | 'DIRECTORY'
  | 'FILE'
  | 'SUBMODULE'
  | 'SYMLINK';

export type CodeFileContent =
  /** Not valid UTF-8, or it holds a NUL byte. No content is returned. */
  | 'BINARY'
  /** text holds the file. */
  | 'TEXT'
  /** Larger than 1,000,000 bytes. No content is returned. */
  | 'TOO_LARGE';

/**
 * What is wrong in a Compose file, as a fixed code (HOST-022; R-150). Errors: TOO_LARGE (the text is larger than 256 KiB),
 * NOT_YAML, TOO_DEEP (deeper than 64 levels), TOO_MANY_NODES (more than the check reads), MORE_THAN_ONE_DOCUMENT,
 * TOP_LEVEL_NOT_MAPPING, KEY_NOT_TEXT, DUPLICATE_KEY, NO_SERVICES (and no `include`), SERVICES_NOT_MAPPING, SERVICES_EMPTY,
 * SERVICE_NOT_MAPPING, NO_IMAGE_OR_BUILD (a service with no `image`, `build`, `extends`, `provider` or merge key),
 * WRONG_TYPE (the value of a known key of a service has a form that Compose does not accept), RESTART_NOT_KNOWN (the
 * value of `restart` is not a restart policy). Warnings: UNKNOWN_TOP_LEVEL_KEY, UNKNOWN_SERVICE_KEY (Compose does not
 * know the key; a key that starts with `x-` is not a problem), VERSION_OBSOLETE (Compose ignores `version`).
 */
export type ComposeFileProblemCode =
  | 'DUPLICATE_KEY'
  | 'KEY_NOT_TEXT'
  | 'MORE_THAN_ONE_DOCUMENT'
  | 'NOT_YAML'
  | 'NO_IMAGE_OR_BUILD'
  | 'NO_SERVICES'
  | 'RESTART_NOT_KNOWN'
  | 'SERVICES_EMPTY'
  | 'SERVICES_NOT_MAPPING'
  | 'SERVICE_NOT_MAPPING'
  | 'TOO_DEEP'
  | 'TOO_LARGE'
  | 'TOO_MANY_NODES'
  | 'TOP_LEVEL_NOT_MAPPING'
  | 'UNKNOWN_SERVICE_KEY'
  | 'UNKNOWN_TOP_LEVEL_KEY'
  | 'VERSION_OBSOLETE'
  | 'WRONG_TYPE';

/** ERROR: Compose refuses the file. WARNING: Compose reads the file and ignores the part (HOST-022). */
export type ComposeFileProblemSeverity =
  | 'ERROR'
  | 'WARNING';

/**
 * The one state of a Compose project, which the hub makes from the states of its containers (HOST-019; R-150).
 * The first rule that applies gives the state: FAILING, a container restarts or is dead; UNKNOWN, a container has a
 * state this hub does not know; PAUSED, no container runs and one is paused; STOPPED, no container runs;
 * PARTLY_RUNNING, some containers run and some do not; UNHEALTHY, every container runs and one fails its health check;
 * RUNNING. A container that ended is one that does not run, with any exit status: the list of Docker cannot tell a
 * set-up step that finished from a service that was stopped.
 */
export type ComposeProjectState =
  | 'FAILING'
  | 'PARTLY_RUNNING'
  | 'PAUSED'
  | 'RUNNING'
  | 'STOPPED'
  | 'UNHEALTHY'
  | 'UNKNOWN';

/**
 * What the caller must know about the Compose file of a `docker run` command (HOST-022). DETACH_NOT_NEEDED: `-d` changes
 * nothing, Compose starts a service in the background. REMOVE_NOT_KEPT: `--rm` has no key in a Compose file.
 * VARIABLES_KEPT: a `$NAME` or `${NAME}` stays as text, and Compose fills it when it starts the project. DOLLAR_WRITTEN: a
 * `$` that is a character is written `$$`. EXTERNAL_NETWORK: a network of the command is `external`, it must exist before
 * the project starts. VOLUME_NAME_KEPT: a volume keeps its name of Docker, so the project uses the same volume.
 * UNKNOWN_OPTION_READ_AS_FLAG: an option that Docker does not have was read as an option with no value; make sure that
 * the image is the right word.
 */
export type ComposeRunNote =
  | 'DETACH_NOT_NEEDED'
  | 'DOLLAR_WRITTEN'
  | 'EXTERNAL_NETWORK'
  | 'REMOVE_NOT_KEPT'
  | 'UNKNOWN_OPTION_READ_AS_FLAG'
  | 'VARIABLES_KEPT'
  | 'VOLUME_NAME_KEPT';

/**
 * Why a `docker run` command was not changed into a Compose file, as a fixed code (HOST-022; R-150). TOO_LARGE: the
 * command is larger than 64 KiB. NO_COMMAND: the text is empty. NOT_DOCKER_RUN: the command is not `docker run` or
 * `docker container run` (an optional `sudo` first). COMMAND_SUBSTITUTION: `$(` or a backtick. PIPE. MORE_THAN_ONE_COMMAND:
 * `;`, `&&`, `||`, `&`, or a line break with no backslash before it. REDIRECTION: `<` or `>`. SHELL_SYNTAX: a group in
 * round brackets or a comment. VARIABLE_NOT_KEPT: a variable that cannot stay as text in a Compose file (`$1`, `$?`,
 * `${NAME%x}`, a quote in `${...}`); `$NAME`, `${NAME}` and `${NAME:-text}` stay. ARITHMETIC_EXPANSION: `$[`.
 * BRACE_EXPANSION: a list or a range in braces out of quotes, such as `{80,443}`. TILDE_EXPANSION: a `~` out of quotes at the
 * start of a word or after `=` or `:`. PATTERN: `*`, `?` or `[` out of quotes. UNCLOSED_QUOTE. CONTROL_CHARACTER (also a
 * carriage return that is not part of a line end). OPTION_WITHOUT_VALUE: the last option needs a value. NO_IMAGE: the
 * command names no image. TOO_MANY_NETWORKS: more than 32 networks or more than 32 network aliases. FILE_TOO_LARGE: the
 * Compose file would be larger than 256 KiB, the most that composeFileCheck reads.
 */
export type ComposeRunRefusal =
  | 'ARITHMETIC_EXPANSION'
  | 'BRACE_EXPANSION'
  | 'COMMAND_SUBSTITUTION'
  | 'CONTROL_CHARACTER'
  | 'FILE_TOO_LARGE'
  | 'MORE_THAN_ONE_COMMAND'
  | 'NOT_DOCKER_RUN'
  | 'NO_COMMAND'
  | 'NO_IMAGE'
  | 'OPTION_WITHOUT_VALUE'
  | 'PATTERN'
  | 'PIPE'
  | 'REDIRECTION'
  | 'SHELL_SYNTAX'
  | 'TILDE_EXPANSION'
  | 'TOO_LARGE'
  | 'TOO_MANY_NETWORKS'
  | 'UNCLOSED_QUOTE'
  | 'VARIABLE_NOT_KEPT';

export type ConnectionTestInput = {
  credential?: SshCredentialInput | null | undefined;
  /** Test a saved device, or test unsaved values from the form (DEV-013). */
  deviceId?: string | null | undefined;
  host?: string | null | undefined;
  password?: PasswordCredentialInput | null | undefined;
  protocol?: Protocol | null | undefined;
  rdp?: RdpSettingsInput | null | undefined;
  ssh?: SshSettingsInput | null | undefined;
  vnc?: VncSettingsInput | null | undefined;
};

export type ContainerActionInput = {
  action: ContainerActionVerb;
  containerId: string;
  deviceId: string;
};

export type ContainerActionVerb =
  | 'RESTART'
  | 'START'
  | 'STOP';

export type ContainerFollowEnd =
  | 'EXPIRED'
  | 'HOLDER_LOST'
  | 'SOURCE_RESET'
  | 'STOPPED'
  | 'TARGET_LOST'
  | 'UNAVAILABLE';

export type ContainerFollowGapReason =
  | 'RETENTION'
  | 'SOURCE_DROPPED'
  | 'SOURCE_RESET';

/** One line of the log of a container: what it wrote to either output stream. */
export type ContainerFollowState =
  | 'ENDED'
  | 'FOLLOWING'
  | 'PENDING'
  | 'UNAVAILABLE';

/** What the status text of a container says of its health check. NONE: no health check, or not running. */
export type ContainerHealth =
  | 'HEALTHY'
  | 'NONE'
  | 'STARTING'
  | 'UNHEALTHY';

/**
 * Why the hub cannot say whether a newer image exists (HOST-021). PINNED_DIGEST: the container names its image by a
 * digest. OTHER_REGISTRY: the image is of a registry that Anima does not read (it reads Docker Hub, ghcr.io, quay.io and
 * mcr.microsoft.com, with no account). NO_NAME: the container names an identifier, or a name no registry accepts.
 * NO_LOCAL_DIGEST: Docker keeps no registry digest for the tag (the image was built on the device, or the tag is not on
 * the device now). NOT_AT_REGISTRY: the registry has no such tag for a reader with no account (private, or gone).
 * REGISTRY_NOT_READ: the registry did not answer as a registry does or in time, the hub may not reach it, or the device
 * has more than 40 different tags.
 */
export type ContainerImageUpdateReason =
  | 'NOT_AT_REGISTRY'
  | 'NO_LOCAL_DIGEST'
  | 'NO_NAME'
  | 'OTHER_REGISTRY'
  | 'PINNED_DIGEST'
  | 'REGISTRY_NOT_READ';

/** Whether a newer image exists for a container (HOST-021; R-150). UP_TO_DATE: the registry gives the digest that the device has for the tag. NEWER_IMAGE: it gives a different digest, so a pull would get a newer image. NOT_KNOWN: the hub cannot say; reason says why. */
export type ContainerImageUpdateState =
  | 'NEWER_IMAGE'
  | 'NOT_KNOWN'
  | 'UP_TO_DATE';

/** What Docker says a container is doing. UNKNOWN is a state this hub does not know. */
export type ContainerState =
  | 'CREATED'
  | 'DEAD'
  | 'EXITED'
  | 'PAUSED'
  | 'REMOVING'
  | 'RESTARTING'
  | 'RUNNING'
  | 'UNKNOWN';

export type CreateCheckInput = {
  config: CheckConfigInput;
  degradedThresholdMs?: number | null | undefined;
  deviceId: string;
  intervalSeconds?: number | null | undefined;
  invert?: boolean | null | undefined;
  name: string;
  parentId?: string | null | undefined;
  retries?: number | null | undefined;
  retryIntervalSeconds?: number | null | undefined;
};

export type CreateDeviceInput = {
  /** When true (the default), the hub adds one ICMP check (spec 6.2). */
  addDefaultCheck?: boolean | null | undefined;
  host: string;
  kind?: string | null | undefined;
  macAddress?: string | null | undefined;
  metricsSource?: MetricsSource | null | undefined;
  name: string;
  os?: OperatingSystem | null | undefined;
  rdp?: RdpSettingsInput | null | undefined;
  sessionLimit?: number | null | undefined;
  siteId: string;
  ssh?: SshSettingsInput | null | undefined;
  tags?: Array<string> | null | undefined;
  transfer?: TransferPolicyInput | null | undefined;
  vnc?: VncSettingsInput | null | undefined;
};

/** What the daemon of a device waits for from a person at that device (R-364). */
export type DaemonNeed =
  /** macOS waits for the person to allow the daemon to read its token in the Keychain (R-322). */
  | 'KEYCHAIN';

export type DeliveryReason =
  | 'BAD_ADDRESS'
  | 'CONNECTION_FAILED'
  | 'HTTP_STATUS'
  | 'NOT_UNDERSTOOD'
  | 'NO_STARTTLS'
  | 'SECRET_UNREADABLE'
  | 'SETUP_FAILED'
  | 'SMTP_REFUSED'
  | 'TARGET_NOT_PERMITTED'
  | 'TIMED_OUT'
  | 'TLS_FAILED';

export type DeviceFilter = {
  /** Case-insensitive substring of the name. */
  name?: string | null | undefined;
  siteId?: string | null | undefined;
  status?: Array<Status> | null | undefined;
  tags?: Array<string> | null | undefined;
};

/** The whole new device policy of a device. */
export type DevicePolicyInput = {
  diskSharePercent: number;
  idleOnly: boolean;
  mainsOnly: boolean;
  memorySharePercent: number;
  quietHours?: QuietHoursInput | null | undefined;
};

/**
 * Ties and orders (R-044). Names compare in byte order.
 * NAME: name.
 * STATUS: worst first in severity order DOWN, DEGRADED, UNKNOWN, MAINTENANCE, UP; then name.
 * UPTIME: lowest 24 h uptime first, null last; then name.
 * The client uses the same order when it re-sorts on live changes.
 */
export type DeviceSort =
  | 'NAME'
  | 'STATUS'
  | 'UPTIME';

export type DeviceThresholdEvidenceState =
  | 'ABOVE'
  | 'BELOW'
  | 'MIXED'
  | 'STALE'
  | 'UNKNOWN';

export type DeviceThresholdMetric =
  | 'CPU'
  | 'MEMORY';

export type DeviceThresholdOperation =
  | 'CLEAR_MUTE'
  | 'CREATE'
  | 'MUTE'
  | 'UPDATE';

export type DeviceThresholdRequestState =
  | 'APPROVED'
  | 'EXPIRED'
  | 'INELIGIBLE'
  | 'PENDING';

export type DeviceThresholdScopeInput = {
  deviceId: string;
  expiresAt: string;
};

export type DispatchWorkflowInput = {
  /** A branch of this repository. */
  branch: string;
  /** At most 25. */
  inputs?: Array<WorkflowInputValue> | null | undefined;
  repository: string;
  workflowId: string;
};

export type DisplayInput = {
  dpi?: number | null | undefined;
  heightPx: number;
  timezone?: string | null | undefined;
  /** Only these values come from the client (GW-012). */
  widthPx: number;
};

export type DnsConfigInput = {
  expected?: string | null | undefined;
  name: string;
  recordType?: DnsRecordType | null | undefined;
  resolver?: string | null | undefined;
};

export type DnsRecordType =
  | 'A'
  | 'AAAA'
  | 'CNAME'
  | 'MX'
  | 'NS'
  | 'PTR'
  | 'SRV'
  | 'TXT';

export type DockerConfigInput = {
  container: string;
  timeoutMs?: number | null | undefined;
};

export type DockerPruneInput = {
  deviceId: string;
  /** At least one member, each one time. */
  what: Array<DockerPruneMember>;
};

/** What a clean-up removes (HOST-023; K10 Section 6.4.10). CONTAINERS: the stopped containers of the applications that Anima installed. NETWORKS: the networks of such an application that no container uses. IMAGES: the images pulled for an application that no container uses. With the setting All containers of the machine on, each means what the prune of Docker removes. None takes an image that a kept version holds, a protected name or an adopted project. There is no volume member: a volume goes only with its application (OD-HOST-69). */
export type DockerPruneMember =
  | 'CONTAINERS'
  | 'IMAGES'
  | 'NETWORKS';

export type DomainExpiryConfigInput = {
  domain: string;
  timeoutMs?: number | null | undefined;
  /** 1 to 365 (R-093). */
  warnDays?: number | null | undefined;
};

/** What a drive is made of, detected from its transport and rotation (MET-027). */
export type DriveKind =
  | 'DISK'
  | 'HDD'
  | 'NVME'
  | 'SSD';

export type EmailSettingsInput = {
  from: string;
  host: string;
  password?: string | null | undefined;
  port?: number | null | undefined;
  security?: SmtpSecurity | null | undefined;
  to: Array<string>;
  username?: string | null | undefined;
};

export type EventFilter = {
  deviceId?: string | null | undefined;
  severity?: Array<Severity> | null | undefined;
  since?: string | null | undefined;
  source?: Array<EventSource> | null | undefined;
  /** Only events whose message or device name holds this text, with case ignored. 1 to 200 characters; blank matches every event (LOG-011). */
  text?: string | null | undefined;
};

export type EventSource =
  | 'ACCESS'
  | 'CHECK'
  | 'DEVICE'
  | 'HUB'
  | 'METRICS'
  | 'NOTIFICATION'
  | 'SESSION'
  | 'VPN';

/** The program that keeps a found model (K11 Section 8). */
export type FoundModelTool =
  /** A folder that the owner of the machine named in modelFolders. */
  | 'FOLDER'
  | 'HUGGINGFACE'
  | 'LM_STUDIO'
  | 'OLLAMA';

export type GithubAppInput = {
  /** Digits only. */
  appId: string;
  /** Digits only. */
  installationId: string;
  label: string;
  /** SECRET. The App's private key as PEM text. Never returned, logged or put in the audit log (PRJ-018). */
  privateKey: string;
};

export type GithubConnectFailure =
  | 'EXCHANGE_REFUSED'
  | 'EXPIRED'
  | 'GITHUB_UNREACHABLE'
  | 'KEY_REFUSED'
  | 'REPLY_UNUSABLE';

export type GithubConnectPhase =
  | 'APP_CREATED'
  | 'AT_GITHUB'
  | 'CANCELLED'
  | 'CONNECTED'
  | 'FAILED'
  | 'WAITING_FOR_BROWSER';

export type GpuVendor =
  | 'AMD'
  | 'APPLE'
  | 'INTEL'
  | 'NVIDIA';

export type GroupConfigInput = {
  childIds: Array<string>;
};

/** The kind of a place where a thing runs: a machine today, a cluster later (HOST-052). */
export type HostPlaceKind =
  | 'MACHINE';

export type HostingApplyRecoveryFailure =
  | 'APPLY_FAILED'
  | 'APPLY_STOPPED';

export type HostingApplyRecoveryInput = {
  after?: string | null | undefined;
  applicationId?: string | null | undefined;
  deviceId?: string | null | undefined;
  first?: number | null | undefined;
  source?: HostingApplyRecoverySource | null | undefined;
  state?: WorkJobState | null | undefined;
};

export type HostingApplyRecoverySource =
  | 'DIRECT'
  | 'HANDOFF';

export type HostingApprovalInput = {
  id: string;
  recipeRevision: string;
  revision: number;
  totpCode: string;
};

export type HostingDomainIngressInput = {
  connectionId: string;
  expectedRevision?: number | null | undefined;
  mode: HostingDomainIngressMode;
};

export type HostingDomainIngressMode =
  | 'CLOUDFLARE_TUNNEL'
  | 'MANUAL_DNS'
  | 'PUBLIC_ORIGIN';

export type HostingDomainIngressSelection = {
  connectionId: string;
  digest: string;
  expectedRevision?: number | null | undefined;
  requestId: string;
};

export type HostingDomainInput = {
  provider: HostingDomainProvider;
  zone?: string | null | undefined;
};

export type HostingDomainProvider =
  | 'CLOUDFLARE'
  | 'MANUAL';

export type HostingDomainState =
  | 'EXPIRED'
  | 'PENDING_DNS_PROOF'
  | 'PENDING_REVIEW'
  | 'REQUESTER_UNAVAILABLE';

export type HostingIngressAvailabilityReason =
  | 'PROVIDER_SCOPE_REVIEW_REQUIRED'
  | 'PUBLIC_PROBE_REVIEW_REQUIRED';

export type HostingIngressEvidence =
  | 'PENDING'
  | 'UNKNOWN';

export type HostingIngressGuidanceState =
  | 'PREVIOUS'
  | 'PROPOSED'
  | 'SELECTED';

export type HostingIngressRecordKind =
  | 'A'
  | 'AAAA';

export type HostingIngressState =
  | 'EXPIRED'
  | 'PENDING_REVIEW'
  | 'REQUESTER_UNAVAILABLE'
  | 'SELECTED';

export type HostingObservedApplyHealth =
  | 'HEALTHY'
  | 'NOT_WAITED'
  | 'NO_CHECK'
  | 'UNHEALTHY'
  | 'UNKNOWN';

export type HostingRequestState =
  | 'EXPIRED'
  | 'PENDING_REVIEW'
  | 'QUEUED';

export type HostingReviewBlocker =
  | 'HOSTED_APPROVAL_UNAVAILABLE'
  | 'OPERATOR_APPROVAL_REQUIRED';

export type HostingRouteApprovalInput = {
  id: string;
  revision: number;
  totpCode: string;
};

export type HostingRouteCheckApprovalInput = {
  id: string;
  revision: number;
  totpCode: string;
};

export type HostingRouteCheckBlocker =
  | 'CHECK_IN_PROGRESS'
  | 'CHECK_OUTCOME_UNAVAILABLE'
  | 'DNS_POLICY_UNAVAILABLE'
  | 'HOSTED_APPROVAL_UNAVAILABLE'
  | 'OPERATOR_APPROVAL_REQUIRED'
  | 'REVIEW_STALE';

export type HostingRouteCheckObservation =
  | 'NOT_VERIFIED'
  | 'VERIFIED';

export type HostingRouteCheckRule =
  | 'CONFIGURED_PUBLIC_ADDRESS'
  | 'HUB_BOUND_TXT';

export type HostingRouteCheckState =
  | 'CHECKED'
  | 'CHECKING'
  | 'EXPIRED'
  | 'INDETERMINATE'
  | 'NOT_APPLIED'
  | 'PENDING_REVIEW';

export type HostingRouteLocalRecord =
  | 'CERTIFICATE_AND_KEY'
  | 'TRAFFIC_COUNTERS';

export type HostingRouteRemovalApproval = {
  id: string;
  reviewDigest: string;
  revision: number;
  totpCode: string;
};

export type HostingRouteRemovalBlocker =
  | 'HOSTED_APPROVAL_UNAVAILABLE'
  | 'OPERATOR_APPROVAL_REQUIRED';

export type HostingRouteRemovalReviewIssue =
  | 'TARGET_CHANGED_OR_MISSING';

export type HostingRouteRemovalState =
  | 'EXPIRED'
  | 'PENDING_REVIEW'
  | 'REMOVED';

export type HostingRouteRequestBlocker =
  | 'HOSTED_APPROVAL_UNAVAILABLE'
  | 'OPERATOR_APPROVAL_REQUIRED';

export type HostingRouteRequestState =
  | 'EXPIRED'
  | 'PENDING_REVIEW'
  | 'REGISTERED';

export type HostingWildcardPreviewAction =
  | 'PREVIEW_ONLY';

export type HostingWildcardPreviewState =
  | 'DESIRED_RECORD'
  | 'TARGET_UNCONFIGURED';

export type HttpAuthInput =
  {   basic: BasicAuthInput; bearerToken?: never; }
  |  { basic?: never;   bearerToken: string; };

export type HttpAuthKind =
  | 'BASIC'
  | 'BEARER'
  | 'NONE';

export type HttpConfigInput = {
  acceptedStatus?: Array<StatusRangeInput> | null | undefined;
  auth?: HttpAuthInput | null | undefined;
  body?: string | null | undefined;
  headers?: Array<HttpHeaderInput> | null | undefined;
  jsonExpected?: string | null | undefined;
  jsonQuery?: string | null | undefined;
  keyword?: string | null | undefined;
  maxRedirects?: number | null | undefined;
  method?: HttpMethod | null | undefined;
  timeoutMs?: number | null | undefined;
  url: string;
  verifyTls?: boolean | null | undefined;
};

export type HttpHeaderInput = {
  name: string;
  value: string;
};

export type HttpMethod =
  | 'DELETE'
  | 'GET'
  | 'HEAD'
  | 'OPTIONS'
  | 'PATCH'
  | 'POST'
  | 'PUT';

export type HubRunnerEgress =
  | 'OPEN'
  | 'RESTRICTED'
  | 'UNKNOWN';

/** NOT_INSTALLED: `ANIMA_RUNNER_SOCKET` is empty. DOWN: no channel. VERSION_MISMATCH: K12 Section 11. EGRESS_OPEN: the runner found its route out unrestricted and takes no run (K12 Section 2.4). TOO_SMALL: the slice cannot hold a run and the runner takes none (K12 Section 9). READY: a channel, and the runner takes runs. */
export type HubRunnerState =
  | 'DOWN'
  | 'EGRESS_OPEN'
  | 'NOT_INSTALLED'
  | 'READY'
  | 'TOO_SMALL'
  | 'VERSION_MISMATCH';

export type IcmpConfigInput = {
  ipVersion?: IpVersion | null | undefined;
  timeoutMs?: number | null | undefined;
};

export type IpVersion =
  | 'V4'
  | 'V6';

export type IssueCloseReason =
  | 'COMPLETED'
  | 'NOT_PLANNED';

/** A permission that an API key may hold beyond its scope (R-335). Only a login or browser token grants one, only to a key with the scope WRITE, and only when the key is made. */
export type KeyPermission =
  | 'APPLICATION_CONFIGURATION'
  /** Read scoped history for verified application installations (H82). */
  | 'APPLICATION_HISTORY'
  /** Prepare and follow this key's own Catalogue override requests (H75). */
  | 'CATALOGUE_OVERRIDE_REQUEST'
  /** May hold a test device lease (R-724). Grant with a login or browser token. */
  | 'DEVICE_LEASE'
  /** May call setDevicePolicy (CAP-010). */
  | 'DEVICE_POLICY'
  /** Read the thresholds of exactly one opted-in disposable device (H125). */
  | 'DEVICE_THRESHOLD_REQUEST'
  /** Prepare and read a scoped Hosting domain connection request (H115). */
  | 'HOSTING_DOMAIN_REQUEST'
  /** Prepare and follow this key's own Hosting requests (H65). */
  | 'HOSTING_REQUEST'
  /** Prepare and follow this key's own route removal requests (H113). */
  | 'HOSTING_ROUTE_REMOVAL_REQUEST'
  /** Prepare and follow this key's own private pending-route requests (H109). */
  | 'HOSTING_ROUTE_REQUEST';

export type KeyState =
  | 'EXPIRED'
  | 'EXPIRING'
  | 'NEVER'
  | 'TAGGED_WITH_EXPIRY'
  | 'VALID';

/** How a device of the link reaches the hub now (LNK-006). */
export type LinkPath =
  | 'DIRECT'
  /** No packet has crossed yet. */
  | 'NONE'
  | 'RELAYED';

/** Who runs a relay of the link (HMD-083, HMD-087). */
export type LinkRelayKind =
  /** A relay that the hub was given: the operator's own relay, or the Anima.ing relay of a paid hosted hub. */
  | 'OWN'
  /** A shared public relay of the default relay map, which Anima.ing does not run. */
  | 'SHARED';

export type LoginInput = {
  password: string;
  totpCode?: string | null | undefined;
  username: string;
};

/** What an API key is made for: a script that the operator runs, or an AI agent. Set once (LOG-015). */
export type MadeFor =
  | 'AGENT'
  | 'USER';

export type ManagedApplicationConfigState =
  | 'RECONCILING'
  | 'RECORDED'
  | 'UNAVAILABLE';

export type ManagedApplicationRestartMode =
  | 'ALWAYS'
  | 'NO'
  | 'ON_FAILURE'
  | 'UNLESS_STOPPED';

export type ManagedCodeInput = {
  action: unknown;
  generation: string;
  request: string;
  workspace: string;
};

export type ManagedCodePreviewInput = {
  endpoint: string;
  generation: string;
  port: number;
  workspace: string;
};

export type ManagedWorkspaceInput = {
  action: unknown;
  request: string;
  workspace: string;
};

export type MergeMethod =
  | 'MERGE'
  | 'REBASE'
  | 'SQUASH';

export type MergeOutcome =
  /** It was merged before this request. Nothing was changed. */
  | 'ALREADY_MERGED'
  /** GitHub refused or could not be reached. Nothing was changed. */
  | 'FAILED'
  /** From a fork: merge it alone, with forkConfirmed (PRO-013). */
  | 'FORK_REFUSED'
  | 'HEAD_MOVED'
  | 'MERGED'
  /** The repository does not allow this merge method. */
  | 'METHOD_REFUSED'
  /** The hub stopped before it reached this one (90 seconds for the whole request). */
  | 'NOT_ATTEMPTED'
  | 'NOT_FOUND'
  /** Conflict, a failed or missing check, a draft, or closed. */
  | 'NOT_MERGEABLE'
  /** GitHub had not computed whether it can merge. Try again. */
  | 'NOT_READY'
  /** The request was sent and no answer came. It may be merged: read the list again. */
  | 'UNKNOWN';

export type MergePullRequestInput = {
  /** True also merges an UNSTABLE pull request (a check that is not required failed). BLOCKED is never merged. */
  allowFailingChecks?: boolean | null | undefined;
  /** The head commit the operator saw, 40 hex digits. CONFLICT when the head moved since. */
  expectedHeadSha: string;
  /** Required for a pull request from a fork: must equal its headRepository. */
  forkConfirmed?: string | null | undefined;
  method: MergeMethod;
  number: number;
  repository: string;
};

export type MergeState =
  /** The base branch moved and the repository requires an up-to-date branch. */
  | 'BEHIND'
  /** A required check or review is missing. */
  | 'BLOCKED'
  /** No conflict and the checks passed. */
  | 'CLEAN'
  | 'CONFLICT'
  | 'DRAFT'
  /** GitHub has not computed it yet. Ask again. */
  | 'UNKNOWN'
  /** No conflict; a check that is not required failed or still runs. */
  | 'UNSTABLE';

export type MetricKind =
  /** The charge of one battery, 0 to 100; the label is the battery name (MET-032). */
  | 'BATTERY_PERCENT'
  | 'CPU_PERCENT'
  /** The share of time one drive had I/O in flight; the label is the drive name (MET-028). */
  | 'DISK_BUSY_PERCENT'
  | 'DISK_BYTES'
  | 'DISK_PERCENT'
  /** Bytes read from one drive per second; the label is the drive name (MET-028). */
  | 'DISK_READ_BPS'
  /** Bytes written to one drive per second; the label is the drive name (MET-028). */
  | 'DISK_WRITE_BPS'
  /** Memory in use by a unified-memory GPU (Apple), shown as a number, never a VRAM bar (MET-007, R-092 D-6). */
  | 'GPU_MEMORY_BYTES'
  | 'GPU_PERCENT'
  | 'GPU_POWER_W'
  | 'GPU_TEMPERATURE_C'
  | 'LOAD_1'
  | 'LOAD_5'
  | 'LOAD_15'
  | 'MEMORY_BYTES'
  | 'MEMORY_PERCENT'
  | 'NETWORK_IN_BPS'
  | 'NETWORK_OUT_BPS'
  | 'UPTIME_SECONDS'
  | 'VRAM_BYTES'
  | 'VRAM_PERCENT';

export type MetricRange =
  | 'DAY'
  | 'HOUR'
  | 'WEEK';

export type MetricsSource =
  /** Set only by enrolment (MET-011, R-092 D-7). */
  | 'DAEMON'
  | 'NONE'
  | 'SSH';

export type MobileInventoryState =
  | 'EXITED'
  | 'INVALID_OUTPUT'
  | 'MISSING'
  | 'READ'
  | 'TIMED_OUT'
  | 'TOO_LARGE'
  | 'UNKNOWN'
  | 'UNSUPPORTED';

export type MobileRelayInput = {
  token?: string | null | undefined;
  url?: string | null | undefined;
};

/** What a model can do, as the files of its repository say (LIBM-008). A tag is not evidence that a runtime of Anima runs the model, and it selects no runtime (LIBM-009). */
export type ModelCapability =
  | 'AUDIO_CLASSIFICATION'
  | 'AUDIO_GENERATION'
  | 'AUDIO_TO_AUDIO'
  | 'AUDIO_UNDERSTANDING'
  | 'CHAT'
  | 'CODING'
  | 'CONVERSATIONAL_VOICE'
  | 'DEPTH_ESTIMATION'
  | 'DOCUMENT_FIELD_EXTRACTION'
  /** Table and document question answering. */
  | 'DOCUMENT_QUESTION_ANSWERING'
  | 'EMBEDDINGS'
  | 'IMAGE_CLASSIFICATION'
  | 'IMAGE_EDITING'
  | 'IMAGE_GENERATION'
  /** Image segmentation and background masks. */
  | 'IMAGE_SEGMENTATION'
  | 'IMAGE_UNDERSTANDING'
  /** Music and sound-effects generation. */
  | 'MUSIC_GENERATION'
  | 'OBJECT_DETECTION'
  | 'OCR'
  /** Reinforcement-learning policies: a tag of the catalogue only. */
  | 'POLICY'
  /** Keypoint and pose detection. */
  | 'POSE_DETECTION'
  | 'REASONING'
  | 'RERANKING'
  | 'SPOKEN_TRANSLATION'
  | 'STRUCTURED_EXTRACTION'
  | 'SUMMARIZATION'
  | 'TABULAR_CLASSIFICATION'
  | 'TABULAR_REGRESSION'
  | 'TEXT_CLASSIFICATION'
  | 'TEXT_TO_SPEECH'
  /** 3D object, mesh and scene generation (later). */
  | 'THREE_DIMENSIONAL_GENERATION'
  | 'TOKEN_CLASSIFICATION'
  /** Calls the tools that a request names. */
  | 'TOOLS'
  | 'TRANSCRIPTION'
  | 'TRANSLATION'
  | 'UPSCALING'
  | 'VIDEO_CLASSIFICATION'
  | 'VIDEO_EDITING'
  | 'VIDEO_GENERATION'
  | 'VIDEO_UNDERSTANDING'
  | 'VISUAL_DOCUMENT_RETRIEVAL';

/** How a copy came to its machine: pulled from its source, or found where a different program keeps it and used there (K11 Section 2.3). */
export type ModelCopyOrigin =
  | 'FOUND'
  | 'PULLED';

/** Where a copy is. QUEUED waits for its machine; REMOVING waits for its copy_delete. The others are the states of K11 Section 11. */
export type ModelCopyState =
  | 'DOWNLOADED'
  | 'DOWNLOADING'
  | 'FAILED'
  | 'QUEUED'
  | 'REMOVING'
  | 'VALIDATED'
  | 'VALIDATING';

/** The machines and the context of modelFits. Null parts admit all machines and the default context. */
export type ModelFitFilter = {
  /** The tokens of context to estimate; the default is 8192, or the context of the model when it is smaller. */
  contextTokens?: number | null | undefined;
  /** Only this machine. */
  deviceId?: string | null | undefined;
};

/** Whether a variant fits a machine (FIT-005). REDUCED_CONTEXT: only a smaller context fits (FIT-004). UNKNOWN: the model files do not give the layer shape (FIT-002). */
export type ModelFitState =
  | 'FITS'
  | 'REDUCED_CONTEXT'
  | 'TOO_LARGE'
  | 'UNKNOWN';

/** The file format of a variant. */
export type ModelFormat =
  | 'GGUF'
  | 'MLX'
  | 'SAFETENSORS';

/** Where a search of Hugging Face looks (LIBM-004, R-746). */
export type ModelHubScope =
  /** The approved organisations only (LIBM-003), at most 8: unsloth and mlx-community first when they are approved, then the others in name order. */
  | 'APPROVED'
  /** Each owner on Hugging Face. Only when modelHubCommunitySearch is on; it is on by default (R-751). A result of an organisation that is not approved is added only when a person confirms it (addLibraryModel confirmUntrusted). */
  | 'COMMUNITY';

/** The order of the results of a search of Hugging Face, largest or newest first. */
export type ModelHubSort =
  | 'DOWNLOADS'
  | 'LIKES'
  | 'NEWEST'
  | 'TRENDING';

/** What a copy keeps on its machine (K11 Section 11.1). */
export type ModelKeepInput = {
  /** The seconds with no use before the machine unloads the copy, from 60 to 86400; 900 when not given (FIT-022). */
  idleSeconds?: number | null | undefined;
  /** A pinned copy stays loaded, and comes back when other work took its memory (FIT-023). */
  pinned: boolean;
};

/** Where a copy is in the memory of its machine (K11 Section 11.1). */
export type ModelLoadState =
  | 'ACTIVE'
  | 'LOADING'
  | 'READY'
  | 'UNLOADING';

/** Where the weights of a model are: in the memory of the GPU (or the unified memory of Apple silicon), partly in the system memory, or in the system memory of a machine with no usable GPU. */
export type ModelPlacement =
  | 'CPU'
  | 'GPU'
  | 'PARTIAL';

/** How the publisher of a base model gets onto the approved model sources (LIBM-003, R-343). */
export type ModelPublisherApproval =
  /** When a person (not an API key, not an agent) adds a model from an approved repository, the organisation of its base model joins the approved sources. */
  | 'BASE_MODEL'
  /** Only the operator adds an organisation, by hand. */
  | 'BY_HAND';

/** Why a device takes no model work now. */
export type ModelWorkStop =
  /** The machine never asked this hub for work. */
  | 'NO_SWITCH'
  /** The operator set the machine off in the hub, or the hub holds it off for an hour. */
  | 'OFF_IN_HUB'
  | 'ON_BATTERY'
  | 'OPERATOR_ACTIVE'
  | 'QUIET_HOURS'
  /** The switch "takes work" at the machine is off. */
  | 'SWITCH_OFF';

export type NewIssueInput = {
  /** At most 65,536 characters. */
  body?: string | null | undefined;
  /** At most 20, each 1 to 50 characters. */
  labels?: Array<string> | null | undefined;
  repository: string;
  /** 1 to 256 characters. */
  title: string;
};

/** Why a found tool is not usable: a fixed code, never text from the device (CAP-024). */
export type NotUsableReason =
  /** It could not start, or exited with a failure. */
  | 'EXITED'
  /** A reason this hub does not know (a newer daemon's). */
  | 'FAILED'
  /** It ran but printed no version the daemon reads. */
  | 'NO_VERSION'
  /** Its version probe ran past its time limit. */
  | 'TIMED_OUT';

export type NotificationChannelInput = {
  name: string;
  onByDefault?: boolean | null | undefined;
  settings: ChannelSettingsInput;
  /** Null: the default template. */
  template?: NotificationTemplateInput | null | undefined;
};

export type NotificationKind =
  /** An install or an update of an application failed (HOST-036). It names the application, the machine and the reason code, never a line of the log (CR-14, LOG-007), and goes to each channel that is on by default. */
  | 'APPLICATION_FAILED'
  | 'CERTIFICATE_EXPIRY'
  | 'DOMAIN_EXPIRY'
  | 'DOWN'
  /** A reminder of the engine, through the same channels (REM-010; K-E6 Section 5). */
  | 'REMINDER'
  | 'STILL_DOWN'
  | 'TEST'
  | 'UP';

export type NotificationSettingsInput = {
  /** Days 1..365, in any order; at most 5 once duplicates are removed; stored largest first (NOT-006, D-22). */
  certificateDays: Array<number>;
  template: NotificationTemplateInput;
};

export type NotificationTemplateInput = {
  body: string;
  title: string;
};

export type NtfySettingsInput = {
  priority?: number | null | undefined;
  server?: string | null | undefined;
  token?: string | null | undefined;
  topic?: string | null | undefined;
};

export type OpenIn =
  | 'ANIMA_TAB'
  | 'SYSTEM_BROWSER';

export type OpenOrClosed =
  | 'ALL'
  | 'CLOSED'
  | 'OPEN';

export type OperatingSystem =
  /** An iPad; the Anima app on it enrolls it with this value (M3-9 of mobile-plan.md, MOB-044). */
  | 'IPADOS'
  | 'LINUX'
  | 'MACOS'
  | 'OTHER'
  | 'WINDOWS';

export type OsUpdateAction =
  | 'ACTIVATE'
  | 'CHECK'
  | 'DOWNLOAD'
  | 'ROLLBACK';

export type PasswordCredentialInput = {
  password: string;
};

export type PauseReason =
  | 'EXTENSION_OFF'
  | 'OPERATOR';

export type PrivateKeyInput = {
  key: string;
  passphrase?: string | null | undefined;
};

export type ProjectBrowse = {
  /** Only the projects of this group (PRO-061). VALIDATION with ungrouped true. */
  group?: string | null | undefined;
  language?: string | null | undefined;
  maxSizeKib?: number | null | undefined;
  minSizeKib?: number | null | undefined;
  order?: ProjectOrder | null | undefined;
  /** True: only the projects in no group (PRO-061). */
  ungrouped?: boolean | null | undefined;
};

/** A stable device-group UUID with up to 200 project IDs to import (G3). */
export type ProjectGroupImportInput = {
  /** True imports an explicitly empty group; omitted or false keeps the earlier no-op. Never imports a foreign-only group. */
  includeEmpty?: boolean | null | undefined;
  name: string;
  projects: Array<string>;
  source: string;
};

export type ProjectOrder =
  | 'COMMIT_COUNT'
  | 'CREATED'
  | 'LAST_COMMIT'
  | 'NAME'
  | 'STARS';

export type ProjectRecipeBuildInput = {
  /** 40 hexadecimal digits. */
  commit: string;
  /** Optional. Only this device gets the job (OD-W53). */
  deviceId?: string | null | undefined;
  recipe: BuildRecipe;
  /** ProjectRepository.id. */
  repository: string;
  /** A UUID that the client makes once for each request. */
  request: string;
  /** LINUX_X86_64 or DARWIN_UNIVERSAL. The hub refuses WINDOWS_X86_64. */
  target: BuildTarget;
  /** A semantic version for the program that the build makes. The hub checks its form only. */
  version: string;
};

export type Protocol =
  | 'RDP'
  | 'SSH'
  | 'VNC';

export type PullRequestState =
  | 'CLOSED'
  | 'MERGED'
  | 'OPEN';

export type PullRequestTargetInput = {
  expectedHeadSha: string;
  number: number;
  repository: string;
};

/** start and end as HH:MM; timeZone an IANA name, for example Europe/London. */
export type QuietHoursInput = {
  end: string;
  start: string;
  timeZone: string;
};

export type RdpResizeMethod =
  | 'DISPLAY_UPDATE'
  | 'RECONNECT';

export type RdpSecurity =
  | 'ANY'
  | 'NLA'
  | 'NLA_EXT'
  | 'RDP'
  | 'TLS'
  | 'VMCONNECT';

export type RdpSettingsInput = {
  audioOut?: boolean | null | undefined;
  domain?: string | null | undefined;
  enabled: boolean;
  ignoreCertificate?: boolean | null | undefined;
  microphone?: boolean | null | undefined;
  port?: number | null | undefined;
  resizeMethod?: RdpResizeMethod | null | undefined;
  security?: RdpSecurity | null | undefined;
  sharedDrive?: boolean | null | undefined;
  username: string;
};

/** Whether the hub can read and change a repository on GitHub now. */
export type RepositoryAccess =
  /** The connection no longer lists it. */
  | 'GONE'
  | 'LEFT_OUT'
  /** GitHub refused the key of its account. */
  | 'NEEDS_RECONNECT'
  /** No source account holds it (the account was removed and the records kept). */
  | 'NOT_CONNECTED'
  /** Its account is paused. */
  | 'PAUSED'
  | 'READY';

export type RepositorySign =
  | 'COMPOSE_FILE'
  | 'DOCKERFILE'
  | 'TAURI_CONF'
  | 'VERCEL_DEPLOYMENT'
  | 'VERCEL_JSON'
  | 'WRANGLER_CONFIG';

export type ResourceKind =
  | 'CLOUDFLARE'
  | 'DESKTOP_APPLICATION'
  | 'SERVER'
  | 'VERCEL';

export type ResourceState =
  | 'CONFIRMED'
  | 'FOUND_IN_REPOSITORY';

export type RetentionSubject =
  | 'DELIVERIES'
  | 'EVENTS'
  | 'HEARTBEATS'
  | 'METRICS';

export type ScreenSharingSetupState =
  /** The daemon could not set the password. */
  | 'FAILED'
  /** The computer has no krfb (LVS-002). */
  | 'NO_SERVER'
  /** The hub holds the request; the daemon has not answered yet. */
  | 'PENDING'
  /** The daemon set the VNC password of krfb and the hub stored it. */
  | 'SET';

export type SessionEndReason =
  | 'AUTH_FAILED'
  | 'GATEWAY_ERROR'
  | 'HOST_KEY_MISMATCH'
  | 'HUB_SHUTDOWN'
  | 'OPERATOR'
  /** The client sent an instruction that does not decode (GW-011, R-034). */
  | 'PROTOCOL_ERROR'
  | 'REMOTE_CLOSED'
  /** The RDP certificate differs from the accepted one (D-5). */
  | 'SERVER_CERTIFICATE_MISMATCH'
  | 'TIMEOUT'
  /** The VNC server offers no sign-in that uses a user name, and the device record has one (LVS-008). */
  | 'VNC_USER_NAME_NOT_USED';

export type Severity =
  | 'ERROR'
  | 'INFO'
  | 'WARNING';

export type SiteRouteState =
  | 'NO_ROUTER'
  | 'OFFLINE'
  | 'SERVING';

export type SmtpSecurity =
  | 'STARTTLS'
  | 'TLS';

export type SnmpConfigInput = {
  authPassword?: string | null | undefined;
  community?: string | null | undefined;
  expected?: string | null | undefined;
  oid: string;
  port?: number | null | undefined;
  privacyPassword?: string | null | undefined;
  timeoutMs?: number | null | undefined;
  username?: string | null | undefined;
  version?: SnmpVersion | null | undefined;
};

export type SnmpVersion =
  | 'V2C'
  | 'V3';

export type SourceBuildInput = {
  commit: string;
  memoryMib?: number | null | undefined;
  repository: string;
  request?: string | null | undefined;
  strategy?: SourceBuildStrategy;
  target: SourceBuildTarget;
};

export type SourceBuildStrategy =
  | 'AUTO'
  | 'DOCKERFILE'
  | 'RAILPACK';

export type SourceBuildTarget =
  | 'LINUX_AARCH64'
  | 'LINUX_X86_64';

export type SourceHealth =
  | 'NEEDS_RECONNECT'
  | 'NEVER_SYNCED'
  | 'OK'
  | 'PAUSED'
  | 'STALLED'
  | 'STARTING';

export type SshAuth =
  | 'PASSWORD'
  | 'PRIVATE_KEY';

export type SshCredentialInput =
  {   password: string; privateKey?: never; }
  |  { password?: never;   privateKey: PrivateKeyInput; };

export type SshSettingsInput = {
  auth: SshAuth;
  enabled: boolean;
  port?: number | null | undefined;
  username: string;
};

export type StartGithubConnectInput = {
  /** 1 to 64 characters. Null: the login of the App's owner. */
  label?: string | null | undefined;
  /** A GitHub organisation login. Null: the operator's own account. The graphical client offers the personal account only. */
  organisation?: string | null | undefined;
};

export type StartSessionInput = {
  deviceId: string;
  display: DisplayInput;
  protocol: Protocol;
  /** Open an RDP or VNC session without control or data transfer. */
  viewOnly?: boolean | null | undefined;
};

export type Status =
  | 'DEGRADED'
  | 'DOWN'
  | 'MAINTENANCE'
  | 'UNKNOWN'
  | 'UP';

export type StatusRangeInput = {
  from: number;
  to: number;
};

export type SyncOutcome =
  | 'FAILED'
  | 'OK'
  | 'STOPPED';

export type SyncTrigger =
  | 'CONNECT'
  | 'MANUAL'
  | 'SCHEDULE';

export type SystemdConfigInput = {
  timeoutMs?: number | null | undefined;
  unit: string;
};

export type TailscalePingConfigInput = {
  target?: string | null | undefined;
  timeoutMs?: number | null | undefined;
};

export type TcpConfigInput = {
  port: number;
  timeoutMs?: number | null | undefined;
};

export type TlsConfigInput = {
  port?: number | null | undefined;
  serverName?: string | null | undefined;
  timeoutMs?: number | null | undefined;
};

export type TokenScope =
  | 'READ'
  | 'WRITE';

export type TransferPolicyInput = {
  copy?: boolean | null | undefined;
  download?: boolean | null | undefined;
  paste?: boolean | null | undefined;
  upload?: boolean | null | undefined;
};

export type UpdateCheckInput = {
  config?: CheckConfigInput | null | undefined;
  degradedThresholdMs?: number | null | undefined;
  intervalSeconds?: number | null | undefined;
  invert?: boolean | null | undefined;
  name?: string | null | undefined;
  parentId?: string | null | undefined;
  retries?: number | null | undefined;
  retryIntervalSeconds?: number | null | undefined;
};

export type UpdateDeviceInput = {
  host?: string | null | undefined;
  kind?: string | null | undefined;
  /** An empty string clears the address. */
  macAddress?: string | null | undefined;
  maintenance?: boolean | null | undefined;
  metricsSource?: MetricsSource | null | undefined;
  name?: string | null | undefined;
  os?: OperatingSystem | null | undefined;
  rdp?: RdpSettingsInput | null | undefined;
  /** 1..100; 0 clears the limit. */
  sessionLimit?: number | null | undefined;
  siteId?: string | null | undefined;
  ssh?: SshSettingsInput | null | undefined;
  tags?: Array<string> | null | undefined;
  transfer?: TransferPolicyInput | null | undefined;
  vnc?: VncSettingsInput | null | undefined;
};

export type VncCredentialSource =
  /** The daemon of the device set it (LVS-005). */
  | 'DAEMON'
  /** An operator typed it. */
  | 'OPERATOR';

export type VncSettingsInput = {
  enabled: boolean;
  port?: number | null | undefined;
  username?: string | null | undefined;
};

export type VpnPath =
  | 'DIRECT'
  | 'PEER_RELAY'
  | 'RELAYED'
  | 'UNKNOWN';

export type VpnRole =
  | 'CLIENT'
  | 'DAEMON'
  | 'HUB'
  | 'OTHER'
  | 'ROUTER';

export type WebInterfaceInput = {
  /** Defaults to the URL's host. */
  label?: string | null | undefined;
  openIn?: OpenIn | null | undefined;
  url: string;
};

export type WebhookMethod =
  | 'POST'
  | 'PUT';

/**
 * On update, a secret field that is null keeps the stored value; an empty string clears it where it is optional.
 * When the target changes (webhook origin, ntfy server, email host or port, Apprise server), every stored secret must
 * be sent again or cleared, or the update is VALIDATION. `headers`: null keeps, [] removes all, a list replaces all.
 * The kind of a channel never changes. URLs and servers are https only; a server is an origin only (CR-14).
 */
export type WebhookSettingsInput = {
  headers?: Array<HttpHeaderInput> | null | undefined;
  method?: WebhookMethod | null | undefined;
  url?: string | null | undefined;
};

export type WorkJobState =
  | 'CLAIMED'
  | 'DONE'
  | 'FAILED'
  | 'FINISHING'
  | 'PREPARING'
  | 'QUEUED'
  | 'RUNNING'
  | 'STOPPED';

export type WorkflowConclusion =
  | 'ACTION_REQUIRED'
  | 'CANCELLED'
  | 'FAILURE'
  | 'NEUTRAL'
  | 'OTHER'
  | 'SKIPPED'
  | 'STALE'
  | 'SUCCESS'
  | 'TIMED_OUT';

/** One named input of a workflow started by hand. The operator types the name; GitHub checks it (PRJ-035). */
export type WorkflowInputValue = {
  /** 1 to 100 characters: letters, digits, - and _. */
  name: string;
  /** At most 1,024 characters. */
  value: string;
};

export type WorkflowRunStatus =
  | 'COMPLETED'
  | 'IN_PROGRESS'
  | 'QUEUED';

export type LoginMutationVariables = Exact<{
  input: LoginInput;
}>;


export type LoginMutation = { login: { token: string } };

export type SignInBrowserMutationVariables = Exact<{
  input: LoginInput;
}>;


export type SignInBrowserMutation = { signInBrowser: { expiresAt: string } };

export type ClaimDeviceTokenMutationVariables = Exact<{
  claim: string;
}>;


export type ClaimDeviceTokenMutation = { claimDeviceToken: { token: string } };

export type IssueCommandLineTokenMutationVariables = Exact<{
  computer: string;
}>;


export type IssueCommandLineTokenMutation = { issueCommandLineToken: { token: string } };

export type LogoutMutationVariables = Exact<{ [key: string]: never; }>;


export type LogoutMutation = { logout: boolean };

export type MeQueryVariables = Exact<{ [key: string]: never; }>;


export type MeQuery = { me: { id: string, username: string, totpEnabled: boolean } };

export type CommandLineSignInDetailsMutationVariables = Exact<{
  userCode: string;
}>;


export type CommandLineSignInDetailsMutation = { commandLineSignIn: { computer: string, address: string, createdAt: string, expiresAt: string } | null };

export type ApproveCommandLineSignInMutationVariables = Exact<{
  userCode: string;
  approve: boolean;
}>;


export type ApproveCommandLineSignInMutation = { approveCommandLineSignIn: boolean };

export type CommandLineSessionsQueryVariables = Exact<{
  offset: number;
}>;


export type CommandLineSessionsQuery = { commandLineSessions: Array<{ id: string, computer: string, createdAt: string, lastUsedAt: string | null, expiresAt: string | null, linked: boolean, current: boolean }> };

export type RevokeCommandLineSessionMutationVariables = Exact<{
  id: string;
}>;


export type RevokeCommandLineSessionMutation = { revokeCommandLineSession: boolean };

export type AgentUsageQueryVariables = Exact<{
  filter?: AgentUsageFilter | null | undefined;
  everything?: AgentUsageFilter | null | undefined;
  everyone?: AgentUsageFilter | null | undefined;
}>;


export type AgentUsageQuery = { days: { firstDay: string, lastDay: string, pricesAsOf: string, rows: Array<{ source: AgentSource | null, model: string | null, day: string | null, sessions: number, prompts: number, toolCalls: number, inputTokens: number, outputTokens: number, cacheReadTokens: number, cacheWriteTokens: number, estimatedCostUsd: number | null, unpricedTokens: number }>, total: { sessions: number, prompts: number, toolCalls: number, inputTokens: number, outputTokens: number, cacheReadTokens: number, cacheWriteTokens: number, estimatedCostUsd: number | null, unpricedTokens: number } }, models: { rows: Array<{ source: AgentSource | null, model: string | null, sessions: number, prompts: number, toolCalls: number, inputTokens: number, outputTokens: number, cacheReadTokens: number, cacheWriteTokens: number, estimatedCostUsd: number | null, unpricedTokens: number }> }, devices: { rows: Array<{ sessions: number, prompts: number, toolCalls: number, inputTokens: number, outputTokens: number, cacheReadTokens: number, cacheWriteTokens: number, estimatedCostUsd: number | null, unpricedTokens: number, device: { id: string, name: string } | null }>, devices: Array<{ state: AgentUsageState, device: { id: string, name: string, os: OperatingSystem, distribution: string | null, batteries: Array<{ name: string, state: BatteryState }> } }> }, repositories: { rowsLeftOut: number, rows: Array<{ repository: string | null, sessions: number, prompts: number, toolCalls: number, inputTokens: number, outputTokens: number, cacheReadTokens: number, cacheWriteTokens: number, estimatedCostUsd: number | null, unpricedTokens: number }>, total: { sessions: number, prompts: number, toolCalls: number, inputTokens: number, outputTokens: number, cacheReadTokens: number, cacheWriteTokens: number, estimatedCostUsd: number | null, unpricedTokens: number } }, newest: { rows: Array<{ repository: string | null, day: string | null }> }, shares: { rows: Array<{ source: AgentSource | null, sessions: number, prompts: number, toolCalls: number, inputTokens: number, outputTokens: number, cacheReadTokens: number, cacheWriteTokens: number, estimatedCostUsd: number | null, unpricedTokens: number, device: { id: string, name: string } | null }> }, everyone: { accounts: Array<{ key: string, shortKey: string, source: AgentSource, profile: string | null, plan: string | null, reportedAt: string, devices: Array<{ id: string, name: string }>, limits: Array<{ window: string, usedPercent: number | null, resetsAt: string | null, reached: boolean }> }>, devices: Array<{ state: AgentUsageState, device: { id: string, name: string, os: OperatingSystem, distribution: string | null, batteries: Array<{ name: string, state: BatteryState }> } }> }, sessions: { sessionsLeftOut: number, sessions: Array<{ id: string, source: AgentSource, model: string | null, repository: string | null, startedAt: string, lastUseAt: string, recent: boolean, prompts: number, toolCalls: number, inputTokens: number, outputTokens: number, cacheReadTokens: number, cacheWriteTokens: number, estimatedCostUsd: number | null, unpricedTokens: number, device: { id: string, name: string, os: OperatingSystem, distribution: string | null } }> } };

export type AgentUsageSumsFragment = { sessions: number, prompts: number, toolCalls: number, inputTokens: number, outputTokens: number, cacheReadTokens: number, cacheWriteTokens: number, estimatedCostUsd: number | null, unpricedTokens: number };

export type ApiKeysQueryVariables = Exact<{ [key: string]: never; }>;


export type ApiKeysQuery = { apiKeys: Array<{ id: string, name: string, scope: TokenScope, madeFor: MadeFor, prefix: string, expiresAt: string, createdAt: string, lastUsedAt: string | null }> };

export type CreateApiKeyMutationVariables = Exact<{
  input: ApiKeyInput;
}>;


export type CreateApiKeyMutation = { createApiKey: { secret: string, key: { id: string, name: string, scope: TokenScope, madeFor: MadeFor, prefix: string, expiresAt: string, createdAt: string, lastUsedAt: string | null } } };

export type RevokeApiKeyMutationVariables = Exact<{
  id: string;
}>;


export type RevokeApiKeyMutation = { revokeApiKey: string };

export type RouteMachinesQueryVariables = Exact<{ [key: string]: never; }>;


export type RouteMachinesQuery = { devices: { edges: Array<{ node: { id: string, name: string, ssh: { enabled: boolean } } }> } };

export type AddApplicationRouteMutationVariables = Exact<{
  input: ApplicationRouteInput;
}>;


export type AddApplicationRouteMutation = { addApplicationRoute: { sameSiteAsHub: boolean, route: { id: string, name: string, kind: ApplicationRouteKind, access: ApplicationRouteAccess, applicationId: string, deviceId: string, port: number | null, listenPort: number | null, protocol: string | null, redirectTo: string | null, proof: ApplicationRouteProof, failedReads: number, proofRecordName: string | null, proofRecordValue: string | null, machineConsent: boolean, certificateNotAfter: string | null, waitsFor: ApplicationRouteWait | null, checkedAt: string | null, requests: number, bytesIn: number, bytesOut: number, refused: number, createdAt: string } } };

export type RouteFieldsFragment = { id: string, name: string, kind: ApplicationRouteKind, access: ApplicationRouteAccess, applicationId: string, deviceId: string, port: number | null, listenPort: number | null, protocol: string | null, redirectTo: string | null, proof: ApplicationRouteProof, failedReads: number, proofRecordName: string | null, proofRecordValue: string | null, machineConsent: boolean, certificateNotAfter: string | null, waitsFor: ApplicationRouteWait | null, checkedAt: string | null, requests: number, bytesIn: number, bytesOut: number, refused: number, createdAt: string };

export type ApplicationRoutesQueryVariables = Exact<{ [key: string]: never; }>;


export type ApplicationRoutesQuery = { applicationRoutes: Array<{ id: string, name: string, kind: ApplicationRouteKind, access: ApplicationRouteAccess, applicationId: string, deviceId: string, port: number | null, listenPort: number | null, protocol: string | null, redirectTo: string | null, proof: ApplicationRouteProof, failedReads: number, proofRecordName: string | null, proofRecordValue: string | null, machineConsent: boolean, certificateNotAfter: string | null, waitsFor: ApplicationRouteWait | null, checkedAt: string | null, requests: number, bytesIn: number, bytesOut: number, refused: number, createdAt: string }>, devices: { edges: Array<{ node: { id: string, name: string } }> } };

export type CheckApplicationRouteMutationVariables = Exact<{
  id: string;
}>;


export type CheckApplicationRouteMutation = { checkApplicationRoute: { id: string, name: string, kind: ApplicationRouteKind, access: ApplicationRouteAccess, applicationId: string, deviceId: string, port: number | null, listenPort: number | null, protocol: string | null, redirectTo: string | null, proof: ApplicationRouteProof, failedReads: number, proofRecordName: string | null, proofRecordValue: string | null, machineConsent: boolean, certificateNotAfter: string | null, waitsFor: ApplicationRouteWait | null, checkedAt: string | null, requests: number, bytesIn: number, bytesOut: number, refused: number, createdAt: string } };

export type RemoveApplicationRouteMutationVariables = Exact<{
  id: string;
}>;


export type RemoveApplicationRouteMutation = { removeApplicationRoute: string };

export type HostingRouteCheckReviewFieldsFragment = { id: string, revision: number, expiresAt: string, state: HostingRouteCheckState, blocker: HostingRouteCheckBlocker | null, routeId: string, name: string, kind: ApplicationRouteKind, access: ApplicationRouteAccess, applicationId: string, deviceId: string, port: number | null, listenPort: number | null, protocol: string | null, rule: HostingRouteCheckRule, receipt: { routeId: string, checkedAt: string, observation: HostingRouteCheckObservation, proof: ApplicationRouteProof, failedReads: number, waitsFor: ApplicationRouteWait | null } | null };

export type ReviewHostingRouteCheckQueryVariables = Exact<{
  id: string;
}>;


export type ReviewHostingRouteCheckQuery = { hostingRouteCheckReview: { id: string, revision: number, expiresAt: string, state: HostingRouteCheckState, blocker: HostingRouteCheckBlocker | null, routeId: string, name: string, kind: ApplicationRouteKind, access: ApplicationRouteAccess, applicationId: string, deviceId: string, port: number | null, listenPort: number | null, protocol: string | null, rule: HostingRouteCheckRule, receipt: { routeId: string, checkedAt: string, observation: HostingRouteCheckObservation, proof: ApplicationRouteProof, failedReads: number, waitsFor: ApplicationRouteWait | null } | null } | null };

export type SavedProofForReviewQueryVariables = Exact<{
  id: string;
}>;


export type SavedProofForReviewQuery = { applicationRoute: { id: string, name: string, kind: ApplicationRouteKind, access: ApplicationRouteAccess, applicationId: string, deviceId: string, port: number | null, listenPort: number | null, protocol: string | null, proof: ApplicationRouteProof, checkedAt: string | null } | null };

export type ApproveHostingRouteCheckMutationVariables = Exact<{
  input: HostingRouteCheckApprovalInput;
}>;


export type ApproveHostingRouteCheckMutation = { approveHostingRouteCheck: { id: string, revision: number, expiresAt: string, state: HostingRouteCheckState, blocker: HostingRouteCheckBlocker | null, routeId: string, name: string, kind: ApplicationRouteKind, access: ApplicationRouteAccess, applicationId: string, deviceId: string, port: number | null, listenPort: number | null, protocol: string | null, rule: HostingRouteCheckRule, receipt: { routeId: string, checkedAt: string, observation: HostingRouteCheckObservation, proof: ApplicationRouteProof, failedReads: number, waitsFor: ApplicationRouteWait | null } | null } };

export type HostingRouteRemovalRequestFieldsFragment = { id: string, revision: number, expiresAt: string, reviewPath: string, state: HostingRouteRemovalState, blocker: HostingRouteRemovalBlocker | null, receipt: { routeId: string, removedAt: string } | null };

export type ReviewHostingRouteRemovalQueryVariables = Exact<{
  id: string;
}>;


export type ReviewHostingRouteRemovalQuery = { hostingRouteRemovalReview: { reviewDigest: string | null, issue: HostingRouteRemovalReviewIssue | null, request: { id: string, revision: number, expiresAt: string, reviewPath: string, state: HostingRouteRemovalState, blocker: HostingRouteRemovalBlocker | null, receipt: { routeId: string, removedAt: string } | null }, target: { routeId: string, name: string, kind: ApplicationRouteKind, access: ApplicationRouteAccess, applicationId: string, deviceId: string, port: number | null, listenPort: number | null, protocol: string | null, redirectHost: string | null, waitsFor: ApplicationRouteWait | null, localRecords: Array<HostingRouteLocalRecord> } | null } | null };

export type ApproveExactHostingRouteRemovalMutationVariables = Exact<{
  input: HostingRouteRemovalApproval;
}>;


export type ApproveExactHostingRouteRemovalMutation = { approveHostingRouteRemoval: { id: string, revision: number, expiresAt: string, reviewPath: string, state: HostingRouteRemovalState, blocker: HostingRouteRemovalBlocker | null, receipt: { routeId: string, removedAt: string } | null } };

export type VerifyRemovedHostingRouteQueryVariables = Exact<{
  id: string;
}>;


export type VerifyRemovedHostingRouteQuery = { applicationRoute: { id: string } | null };

export type HostingRouteRequestReviewFieldsFragment = { id: string, revision: number, expiresAt: string, state: HostingRouteRequestState, blocker: HostingRouteRequestBlocker | null, name: string, applicationId: string, deviceId: string, deviceName: string, publishedPort: number, access: ApplicationRouteAccess, sameSiteAsHub: boolean, routeId: string | null, waitsFor: ApplicationRouteWait | null };

export type ReviewPrivateHostingRouteQueryVariables = Exact<{
  id: string;
}>;


export type ReviewPrivateHostingRouteQuery = { hostingRouteReview: { id: string, revision: number, expiresAt: string, state: HostingRouteRequestState, blocker: HostingRouteRequestBlocker | null, name: string, applicationId: string, deviceId: string, deviceName: string, publishedPort: number, access: ApplicationRouteAccess, sameSiteAsHub: boolean, routeId: string | null, waitsFor: ApplicationRouteWait | null } | null };

export type RegisterPrivateHostingRouteMutationVariables = Exact<{
  input: HostingRouteApprovalInput;
}>;


export type RegisterPrivateHostingRouteMutation = { approveHostingRouteRequest: { id: string, revision: number, expiresAt: string, state: HostingRouteRequestState, blocker: HostingRouteRequestBlocker | null, name: string, applicationId: string, deviceId: string, deviceName: string, publishedPort: number, access: ApplicationRouteAccess, sameSiteAsHub: boolean, routeId: string | null, waitsFor: ApplicationRouteWait | null } };

export type BuildersQueryVariables = Exact<{ [key: string]: never; }>;


export type BuildersQuery = { builders: Array<{ id: string, name: string, online: boolean, platform: { os: BuilderOs, arch: BuilderArch } }> };

export type EnrolBuilderMutationVariables = Exact<{
  name: string;
  platform: BuilderPlatformInput;
}>;


export type EnrolBuilderMutation = { enrolBuilder: { token: string, builder: { id: string } } };

export type RevokeBuilderMutationVariables = Exact<{
  id: string;
}>;


export type RevokeBuilderMutation = { revokeBuilder: string };

export type ClaimBuildJobMutationVariables = Exact<{
  platform: BuilderPlatformInput;
}>;


export type ClaimBuildJobMutation = { claimBuildJob: { id: string, target: BuildTarget, version: string, commit: string } | null };

export type ReportBuildJobMutationVariables = Exact<{
  id: string;
  state?: BuildJobState | null | undefined;
  logLines: Array<string> | string;
  failureReason?: string | null | undefined;
}>;


export type ReportBuildJobMutation = { reportBuildJob: { id: string, state: BuildJobState } };

export type BuildUploadUrlsMutationVariables = Exact<{
  id: string;
  files: Array<BuildFileInput> | BuildFileInput;
}>;


export type BuildUploadUrlsMutation = { buildUploadUrls: Array<{ name: string, url: string, expiresAt: string, headers: Array<{ name: string, value: string }> }> };

export type ReleasePublishingQueryVariables = Exact<{ [key: string]: never; }>;


export type ReleasePublishingQuery = { releasePublishing: boolean };

export type ReportBuildUploadedMutationVariables = Exact<{
  id: string;
  files: Array<BuildFileInput> | BuildFileInput;
  feed: string;
}>;


export type ReportBuildUploadedMutation = { reportBuildUploaded: { id: string, state: BuildJobState } };

export type ReleasesQueryVariables = Exact<{
  first?: number | null | undefined;
}>;


export type ReleasesQuery = { releases: { edges: Array<{ node: { id: string, version: string, commit: string, createdAt: string, createdBy: string, jobs: Array<{ id: string, releaseId: string, target: BuildTarget, state: BuildJobState, failureReason: string | null, attempts: number, builderName: string | null, stateChangedAt: string }> } }> } };

export type NextReleaseVersionQueryVariables = Exact<{ [key: string]: never; }>;


export type NextReleaseVersionQuery = { nextReleaseVersion: string | null };

export type CreateReleaseMutationVariables = Exact<{
  version: string;
  commit: string;
  targets: Array<BuildTarget> | BuildTarget;
}>;


export type CreateReleaseMutation = { createRelease: { id: string } };

export type CancelBuildJobMutationVariables = Exact<{
  id: string;
}>;


export type CancelBuildJobMutation = { cancelBuildJob: { id: string, state: BuildJobState } };

export type BuildJobLogQueryVariables = Exact<{
  id: string;
  after?: number | null | undefined;
  first?: number | null | undefined;
}>;


export type BuildJobLogQuery = { buildJobLog: Array<{ sequence: number, text: string }> };

export type BuildJobUpdatedSubscriptionVariables = Exact<{
  jobId?: string | null | undefined;
}>;


export type BuildJobUpdatedSubscription = { buildJobUpdated: { job: { id: string, releaseId: string, target: BuildTarget, state: BuildJobState, failureReason: string | null, attempts: number, builderName: string | null, stateChangedAt: string }, logLines: Array<{ sequence: number, text: string }> } };

export type CatalogueEntriesQueryVariables = Exact<{ [key: string]: never; }>;


export type CatalogueEntriesQuery = { catalogueEntries: Array<{ id: string, name: string, description: string, kind: CatalogueEntryKind, version: string, author: string, tags: Array<string>, documentationUrl: string, marks: Array<CatalogueMarkKind>, class: CatalogueEntryClass, tier: CatalogueTier, reviewedBy: string | null, reviewedOn: string | null, lastMachineTest: string | null, pinned: string, environmentVariables: Array<string>, composeFile: string, digests: Array<string>, networkPorts: Array<{ port: number, protocols: Array<string> }>, origin: { publisher: string, read: string } | null, streams: Array<{ port: number, protocols: Array<string> }>, optionalParts: Array<{ kind: CatalogueOptionalPartKind, path: string, on: boolean, needsMachineSetting: boolean }>, install: { refusal: CatalogueInstallRefusal | null, reason: string | null, needsOpenToNetwork: boolean } }> };

export type CatalogueInstallEntryMutationVariables = Exact<{
  entryId: string;
  deviceId: string;
  digest?: string | null | undefined;
}>;


export type CatalogueInstallEntryMutation = { installCatalogueEntry: { refusal: CatalogueInstallRefusal | null, reason: string | null, apply: { id: string, applicationId: string, deviceId: string, state: string, reason: string | null, health: string | null } | null } };

export type CatalogueInstallApplyQueryVariables = Exact<{
  id: string;
}>;


export type CatalogueInstallApplyQuery = { applicationApply: { id: string, applicationId: string, deviceId: string, state: string, reason: string | null, health: string | null } | null };

type OverrideSlotValue_CatalogueOverrideBooleanValue_Fragment = { __typename: 'CatalogueOverrideBooleanValue', enabled: boolean };

type OverrideSlotValue_CatalogueOverrideChoiceValue_Fragment = { __typename: 'CatalogueOverrideChoiceValue', choice: string };

type OverrideSlotValue_CatalogueOverrideIntegerValue_Fragment = { __typename: 'CatalogueOverrideIntegerValue', number: number };

type OverrideSlotValue_CatalogueOverridePortValue_Fragment = { __typename: 'CatalogueOverridePortValue', service: string, publishedPort: number, containerPort: number, protocol: CatalogueOverridePortProtocol, bindScope: CatalogueOverrideBindScope };

export type OverrideSlotValueFragment =
  | OverrideSlotValue_CatalogueOverrideBooleanValue_Fragment
  | OverrideSlotValue_CatalogueOverrideChoiceValue_Fragment
  | OverrideSlotValue_CatalogueOverrideIntegerValue_Fragment
  | OverrideSlotValue_CatalogueOverridePortValue_Fragment
;

export type ExactCatalogueOverridePlanFragment = { digest: string, entryId: string, entryName: string, entryVersion: string, recipeRevision: string, deviceId: string, deviceName: string, imageDigests: Array<string>, effective: Array<{ slot: string, label: string, default:
      | { __typename: 'CatalogueOverrideBooleanValue', enabled: boolean }
      | { __typename: 'CatalogueOverrideChoiceValue', choice: string }
      | { __typename: 'CatalogueOverrideIntegerValue', number: number }
      | { __typename: 'CatalogueOverridePortValue', service: string, publishedPort: number, containerPort: number, protocol: CatalogueOverridePortProtocol, bindScope: CatalogueOverrideBindScope }
    , effective:
      | { __typename: 'CatalogueOverrideBooleanValue', enabled: boolean }
      | { __typename: 'CatalogueOverrideChoiceValue', choice: string }
      | { __typename: 'CatalogueOverrideIntegerValue', number: number }
      | { __typename: 'CatalogueOverridePortValue', service: string, publishedPort: number, containerPort: number, protocol: CatalogueOverridePortProtocol, bindScope: CatalogueOverrideBindScope }
     }> };

export type CatalogueBrowserOverrideRequestFragment = { id: string, revision: number, expiresAt: string, state: CatalogueOverrideRequestState, blocker: HostingReviewBlocker | null, reviewPath: string, applicationId: string, jobId: string | null, jobState: WorkJobState | null, outcome: CatalogueOverrideOutcome | null, health: CatalogueOverrideHealth | null, plan: { digest: string, entryId: string, entryName: string, entryVersion: string, recipeRevision: string, deviceId: string, deviceName: string, imageDigests: Array<string>, effective: Array<{ slot: string, label: string, default:
        | { __typename: 'CatalogueOverrideBooleanValue', enabled: boolean }
        | { __typename: 'CatalogueOverrideChoiceValue', choice: string }
        | { __typename: 'CatalogueOverrideIntegerValue', number: number }
        | { __typename: 'CatalogueOverridePortValue', service: string, publishedPort: number, containerPort: number, protocol: CatalogueOverridePortProtocol, bindScope: CatalogueOverrideBindScope }
      , effective:
        | { __typename: 'CatalogueOverrideBooleanValue', enabled: boolean }
        | { __typename: 'CatalogueOverrideChoiceValue', choice: string }
        | { __typename: 'CatalogueOverrideIntegerValue', number: number }
        | { __typename: 'CatalogueOverridePortValue', service: string, publishedPort: number, containerPort: number, protocol: CatalogueOverridePortProtocol, bindScope: CatalogueOverrideBindScope }
       }> }, admission: { state: CatalogueOverrideAdmissionState, reason: CatalogueOverrideAdmissionReason | null, readAt: string | null, expiresAt: string | null } };

export type CatalogueOverrideDiscoveryQueryVariables = Exact<{
  id: string;
}>;


export type CatalogueOverrideDiscoveryQuery = { catalogueEntry: { id: string, overrideSlots: Array<{ id: string }> } | null };

export type CatalogueOverrideRecipeQueryVariables = Exact<{
  id: string;
}>;


export type CatalogueOverrideRecipeQuery = { catalogueEntry: { id: string, name: string, version: string, hostingRevision: string, overrideSlots: Array<{ id: string, label: string, kind: CatalogueOverrideKind, minimum: number | null, maximum: number | null, choices: Array<{ id: string, label: string }>, default:
        | { __typename: 'CatalogueOverrideBooleanValue', enabled: boolean }
        | { __typename: 'CatalogueOverrideChoiceValue', choice: string }
        | { __typename: 'CatalogueOverrideIntegerValue', number: number }
        | { __typename: 'CatalogueOverridePortValue', service: string, publishedPort: number, containerPort: number, protocol: CatalogueOverridePortProtocol, bindScope: CatalogueOverrideBindScope }
       }> } | null };

export type PreviewCatalogueOverrideQueryVariables = Exact<{
  input: CatalogueOverrideProposalInput;
}>;


export type PreviewCatalogueOverrideQuery = { catalogueOverridePlan: { digest: string, entryId: string, entryName: string, entryVersion: string, recipeRevision: string, deviceId: string, deviceName: string, imageDigests: Array<string>, effective: Array<{ slot: string, label: string, default:
        | { __typename: 'CatalogueOverrideBooleanValue', enabled: boolean }
        | { __typename: 'CatalogueOverrideChoiceValue', choice: string }
        | { __typename: 'CatalogueOverrideIntegerValue', number: number }
        | { __typename: 'CatalogueOverridePortValue', service: string, publishedPort: number, containerPort: number, protocol: CatalogueOverridePortProtocol, bindScope: CatalogueOverrideBindScope }
      , effective:
        | { __typename: 'CatalogueOverrideBooleanValue', enabled: boolean }
        | { __typename: 'CatalogueOverrideChoiceValue', choice: string }
        | { __typename: 'CatalogueOverrideIntegerValue', number: number }
        | { __typename: 'CatalogueOverridePortValue', service: string, publishedPort: number, containerPort: number, protocol: CatalogueOverridePortProtocol, bindScope: CatalogueOverrideBindScope }
       }> } };

export type PrepareCatalogueOverrideMutationVariables = Exact<{
  input: CatalogueOverridePreparationInput;
}>;


export type PrepareCatalogueOverrideMutation = { prepareCatalogueOverride: { id: string, revision: number, expiresAt: string, state: CatalogueOverrideRequestState, blocker: HostingReviewBlocker | null, reviewPath: string, applicationId: string, jobId: string | null, jobState: WorkJobState | null, outcome: CatalogueOverrideOutcome | null, health: CatalogueOverrideHealth | null, plan: { digest: string, entryId: string, entryName: string, entryVersion: string, recipeRevision: string, deviceId: string, deviceName: string, imageDigests: Array<string>, effective: Array<{ slot: string, label: string, default:
          | { __typename: 'CatalogueOverrideBooleanValue', enabled: boolean }
          | { __typename: 'CatalogueOverrideChoiceValue', choice: string }
          | { __typename: 'CatalogueOverrideIntegerValue', number: number }
          | { __typename: 'CatalogueOverridePortValue', service: string, publishedPort: number, containerPort: number, protocol: CatalogueOverridePortProtocol, bindScope: CatalogueOverrideBindScope }
        , effective:
          | { __typename: 'CatalogueOverrideBooleanValue', enabled: boolean }
          | { __typename: 'CatalogueOverrideChoiceValue', choice: string }
          | { __typename: 'CatalogueOverrideIntegerValue', number: number }
          | { __typename: 'CatalogueOverridePortValue', service: string, publishedPort: number, containerPort: number, protocol: CatalogueOverridePortProtocol, bindScope: CatalogueOverrideBindScope }
         }> }, admission: { state: CatalogueOverrideAdmissionState, reason: CatalogueOverrideAdmissionReason | null, readAt: string | null, expiresAt: string | null } } };

export type CatalogueOverrideReviewQueryVariables = Exact<{
  id: string;
}>;


export type CatalogueOverrideReviewQuery = { catalogueOverrideReview: { id: string, revision: number, expiresAt: string, state: CatalogueOverrideRequestState, blocker: HostingReviewBlocker | null, reviewPath: string, applicationId: string, jobId: string | null, jobState: WorkJobState | null, outcome: CatalogueOverrideOutcome | null, health: CatalogueOverrideHealth | null, plan: { digest: string, entryId: string, entryName: string, entryVersion: string, recipeRevision: string, deviceId: string, deviceName: string, imageDigests: Array<string>, effective: Array<{ slot: string, label: string, default:
          | { __typename: 'CatalogueOverrideBooleanValue', enabled: boolean }
          | { __typename: 'CatalogueOverrideChoiceValue', choice: string }
          | { __typename: 'CatalogueOverrideIntegerValue', number: number }
          | { __typename: 'CatalogueOverridePortValue', service: string, publishedPort: number, containerPort: number, protocol: CatalogueOverridePortProtocol, bindScope: CatalogueOverrideBindScope }
        , effective:
          | { __typename: 'CatalogueOverrideBooleanValue', enabled: boolean }
          | { __typename: 'CatalogueOverrideChoiceValue', choice: string }
          | { __typename: 'CatalogueOverrideIntegerValue', number: number }
          | { __typename: 'CatalogueOverridePortValue', service: string, publishedPort: number, containerPort: number, protocol: CatalogueOverridePortProtocol, bindScope: CatalogueOverrideBindScope }
         }> }, admission: { state: CatalogueOverrideAdmissionState, reason: CatalogueOverrideAdmissionReason | null, readAt: string | null, expiresAt: string | null } } | null };

export type CheckCatalogueOverrideMutationVariables = Exact<{
  id: string;
  revision: number;
}>;


export type CheckCatalogueOverrideMutation = { checkCatalogueOverrideAdmission: { id: string, revision: number, expiresAt: string, state: CatalogueOverrideRequestState, blocker: HostingReviewBlocker | null, reviewPath: string, applicationId: string, jobId: string | null, jobState: WorkJobState | null, outcome: CatalogueOverrideOutcome | null, health: CatalogueOverrideHealth | null, plan: { digest: string, entryId: string, entryName: string, entryVersion: string, recipeRevision: string, deviceId: string, deviceName: string, imageDigests: Array<string>, effective: Array<{ slot: string, label: string, default:
          | { __typename: 'CatalogueOverrideBooleanValue', enabled: boolean }
          | { __typename: 'CatalogueOverrideChoiceValue', choice: string }
          | { __typename: 'CatalogueOverrideIntegerValue', number: number }
          | { __typename: 'CatalogueOverridePortValue', service: string, publishedPort: number, containerPort: number, protocol: CatalogueOverridePortProtocol, bindScope: CatalogueOverrideBindScope }
        , effective:
          | { __typename: 'CatalogueOverrideBooleanValue', enabled: boolean }
          | { __typename: 'CatalogueOverrideChoiceValue', choice: string }
          | { __typename: 'CatalogueOverrideIntegerValue', number: number }
          | { __typename: 'CatalogueOverridePortValue', service: string, publishedPort: number, containerPort: number, protocol: CatalogueOverridePortProtocol, bindScope: CatalogueOverrideBindScope }
         }> }, admission: { state: CatalogueOverrideAdmissionState, reason: CatalogueOverrideAdmissionReason | null, readAt: string | null, expiresAt: string | null } } };

export type ApproveCatalogueOverrideMutationVariables = Exact<{
  input: CatalogueOverrideApprovalInput;
}>;


export type ApproveCatalogueOverrideMutation = { approveCatalogueOverride: { id: string, revision: number, expiresAt: string, state: CatalogueOverrideRequestState, blocker: HostingReviewBlocker | null, reviewPath: string, applicationId: string, jobId: string | null, jobState: WorkJobState | null, outcome: CatalogueOverrideOutcome | null, health: CatalogueOverrideHealth | null, plan: { digest: string, entryId: string, entryName: string, entryVersion: string, recipeRevision: string, deviceId: string, deviceName: string, imageDigests: Array<string>, effective: Array<{ slot: string, label: string, default:
          | { __typename: 'CatalogueOverrideBooleanValue', enabled: boolean }
          | { __typename: 'CatalogueOverrideChoiceValue', choice: string }
          | { __typename: 'CatalogueOverrideIntegerValue', number: number }
          | { __typename: 'CatalogueOverridePortValue', service: string, publishedPort: number, containerPort: number, protocol: CatalogueOverridePortProtocol, bindScope: CatalogueOverrideBindScope }
        , effective:
          | { __typename: 'CatalogueOverrideBooleanValue', enabled: boolean }
          | { __typename: 'CatalogueOverrideChoiceValue', choice: string }
          | { __typename: 'CatalogueOverrideIntegerValue', number: number }
          | { __typename: 'CatalogueOverridePortValue', service: string, publishedPort: number, containerPort: number, protocol: CatalogueOverridePortProtocol, bindScope: CatalogueOverrideBindScope }
         }> }, admission: { state: CatalogueOverrideAdmissionState, reason: CatalogueOverrideAdmissionReason | null, readAt: string | null, expiresAt: string | null } } };

export type CataloguePlanRecipeQueryVariables = Exact<{
  id: string;
}>;


export type CataloguePlanRecipeQuery = { catalogueEntry: { id: string, name: string, hostingRevision: string, digests: Array<string>, environmentVariables: Array<string>, composeFile: string, install: { refusal: CatalogueInstallRefusal | null, reason: string | null, needsOpenToNetwork: boolean } } | null };

export type CataloguePlanMachineQueryVariables = Exact<{
  id: string;
}>;


export type CataloguePlanMachineQuery = { device: { id: string, name: string, status: Status, ssh: { enabled: boolean, credentialStored: boolean, hostKey: { algorithm: string } | null } } | null };

export type CataloguePlanInventoryQueryVariables = Exact<{
  deviceId: string;
}>;


export type CataloguePlanInventoryQuery = { containers: Array<{ name: string, ports: Array<string> }> };

export type CataloguePlanTargetsQueryVariables = Exact<{ [key: string]: never; }>;


export type CataloguePlanTargetsQuery = { applicationApplyTargets: Array<{ id: string }> };

export type HeartbeatAddedSubscriptionVariables = Exact<{ [key: string]: never; }>;


export type HeartbeatAddedSubscription = { heartbeatAdded: { checkId: string, deviceId: string, heartbeat: { at: string, status: Status, responseTimeMs: number | null } } };

export type CheckFieldsFragment = { id: string, type: CheckType, name: string, intervalSeconds: number, retries: number, retryIntervalSeconds: number, degradedThresholdMs: number, invert: boolean, paused: boolean, status: Status, certificateDaysLeft: number | null, domainDaysLeft: number | null, parent: { id: string } | null, lastHeartbeat: { at: string, status: Status, responseTimeMs: number | null, message: string | null } | null, config:
    | { __typename: 'DnsConfig', name: string, recordType: DnsRecordType, resolver: string | null, expected: string | null }
    | { __typename: 'DockerConfig', container: string, timeoutMs: number }
    | { __typename: 'DomainExpiryConfig', domain: string, warnDays: number, timeoutMs: number }
    | { __typename: 'GroupConfig', children: Array<{ id: string, name: string }> }
    | { __typename: 'HttpConfig', url: string, method: HttpMethod, body: string | null, maxRedirects: number, keyword: string | null, jsonQuery: string | null, jsonExpected: string | null, authKind: HttpAuthKind, verifyTls: boolean, timeoutMs: number, headers: Array<{ name: string, value: string | null }>, acceptedStatus: Array<{ from: number, to: number }> }
    | { __typename: 'IcmpConfig', timeoutMs: number, ipVersion: IpVersion }
    | { __typename: 'PushConfig', pushPath: string }
    | { __typename: 'SnmpConfig', port: number, version: SnmpVersion, oid: string, expected: string | null, username: string | null, timeoutMs: number }
    | { __typename: 'SystemdConfig', unit: string, timeoutMs: number }
    | { __typename: 'TailscalePingConfig', target: string | null, timeoutMs: number }
    | { __typename: 'TcpConfig', port: number, timeoutMs: number }
    | { __typename: 'TlsConfig', port: number, serverName: string | null, timeoutMs: number }
   };

export type DockerCheckConfigFragment = { __typename: 'DockerConfig', container: string, timeoutMs: number };

export type SystemdCheckConfigFragment = { __typename: 'SystemdConfig', unit: string, timeoutMs: number };

export type SnmpCheckConfigFragment = { __typename: 'SnmpConfig', port: number, version: SnmpVersion, oid: string, expected: string | null, username: string | null, timeoutMs: number };

export type TailscalePingCheckConfigFragment = { __typename: 'TailscalePingConfig', target: string | null, timeoutMs: number };

export type CheckDefaultsQueryVariables = Exact<{ [key: string]: never; }>;


export type CheckDefaultsQuery = { checkDefaults: { intervalSeconds: number, retries: number, retryIntervalSeconds: number, degradedThresholdMs: number } };

export type SetCheckDefaultsMutationVariables = Exact<{
  input: CheckDefaultsInput;
}>;


export type SetCheckDefaultsMutation = { setCheckDefaults: { intervalSeconds: number, retries: number, retryIntervalSeconds: number, degradedThresholdMs: number } };

export type DeviceChecksQueryVariables = Exact<{
  deviceId: string;
}>;


export type DeviceChecksQuery = { device: { id: string, checks: Array<{ id: string, type: CheckType, name: string, intervalSeconds: number, retries: number, retryIntervalSeconds: number, degradedThresholdMs: number, invert: boolean, paused: boolean, status: Status, certificateDaysLeft: number | null, domainDaysLeft: number | null, parent: { id: string } | null, lastHeartbeat: { at: string, status: Status, responseTimeMs: number | null, message: string | null } | null, config:
        | { __typename: 'DnsConfig', name: string, recordType: DnsRecordType, resolver: string | null, expected: string | null }
        | { __typename: 'DockerConfig', container: string, timeoutMs: number }
        | { __typename: 'DomainExpiryConfig', domain: string, warnDays: number, timeoutMs: number }
        | { __typename: 'GroupConfig', children: Array<{ id: string, name: string }> }
        | { __typename: 'HttpConfig', url: string, method: HttpMethod, body: string | null, maxRedirects: number, keyword: string | null, jsonQuery: string | null, jsonExpected: string | null, authKind: HttpAuthKind, verifyTls: boolean, timeoutMs: number, headers: Array<{ name: string, value: string | null }>, acceptedStatus: Array<{ from: number, to: number }> }
        | { __typename: 'IcmpConfig', timeoutMs: number, ipVersion: IpVersion }
        | { __typename: 'PushConfig', pushPath: string }
        | { __typename: 'SnmpConfig', port: number, version: SnmpVersion, oid: string, expected: string | null, username: string | null, timeoutMs: number }
        | { __typename: 'SystemdConfig', unit: string, timeoutMs: number }
        | { __typename: 'TailscalePingConfig', target: string | null, timeoutMs: number }
        | { __typename: 'TcpConfig', port: number, timeoutMs: number }
        | { __typename: 'TlsConfig', port: number, serverName: string | null, timeoutMs: number }
       }> } | null };

export type CheckHeartbeatsQueryVariables = Exact<{
  id: string;
  first?: number | null | undefined;
  after?: string | null | undefined;
}>;


export type CheckHeartbeatsQuery = { check: { id: string, heartbeats: { pageInfo: { hasNextPage: boolean, endCursor: string | null }, edges: Array<{ node: { at: string, status: Status, responseTimeMs: number | null, message: string | null } }> } } | null };

export type CreateCheckMutationVariables = Exact<{
  input: CreateCheckInput;
}>;


export type CreateCheckMutation = { createCheck: { id: string, type: CheckType, name: string, intervalSeconds: number, retries: number, retryIntervalSeconds: number, degradedThresholdMs: number, invert: boolean, paused: boolean, status: Status, certificateDaysLeft: number | null, domainDaysLeft: number | null, parent: { id: string } | null, lastHeartbeat: { at: string, status: Status, responseTimeMs: number | null, message: string | null } | null, config:
      | { __typename: 'DnsConfig', name: string, recordType: DnsRecordType, resolver: string | null, expected: string | null }
      | { __typename: 'DockerConfig', container: string, timeoutMs: number }
      | { __typename: 'DomainExpiryConfig', domain: string, warnDays: number, timeoutMs: number }
      | { __typename: 'GroupConfig', children: Array<{ id: string, name: string }> }
      | { __typename: 'HttpConfig', url: string, method: HttpMethod, body: string | null, maxRedirects: number, keyword: string | null, jsonQuery: string | null, jsonExpected: string | null, authKind: HttpAuthKind, verifyTls: boolean, timeoutMs: number, headers: Array<{ name: string, value: string | null }>, acceptedStatus: Array<{ from: number, to: number }> }
      | { __typename: 'IcmpConfig', timeoutMs: number, ipVersion: IpVersion }
      | { __typename: 'PushConfig', pushPath: string }
      | { __typename: 'SnmpConfig', port: number, version: SnmpVersion, oid: string, expected: string | null, username: string | null, timeoutMs: number }
      | { __typename: 'SystemdConfig', unit: string, timeoutMs: number }
      | { __typename: 'TailscalePingConfig', target: string | null, timeoutMs: number }
      | { __typename: 'TcpConfig', port: number, timeoutMs: number }
      | { __typename: 'TlsConfig', port: number, serverName: string | null, timeoutMs: number }
     } };

export type UpdateCheckMutationVariables = Exact<{
  id: string;
  input: UpdateCheckInput;
}>;


export type UpdateCheckMutation = { updateCheck: { id: string, type: CheckType, name: string, intervalSeconds: number, retries: number, retryIntervalSeconds: number, degradedThresholdMs: number, invert: boolean, paused: boolean, status: Status, certificateDaysLeft: number | null, domainDaysLeft: number | null, parent: { id: string } | null, lastHeartbeat: { at: string, status: Status, responseTimeMs: number | null, message: string | null } | null, config:
      | { __typename: 'DnsConfig', name: string, recordType: DnsRecordType, resolver: string | null, expected: string | null }
      | { __typename: 'DockerConfig', container: string, timeoutMs: number }
      | { __typename: 'DomainExpiryConfig', domain: string, warnDays: number, timeoutMs: number }
      | { __typename: 'GroupConfig', children: Array<{ id: string, name: string }> }
      | { __typename: 'HttpConfig', url: string, method: HttpMethod, body: string | null, maxRedirects: number, keyword: string | null, jsonQuery: string | null, jsonExpected: string | null, authKind: HttpAuthKind, verifyTls: boolean, timeoutMs: number, headers: Array<{ name: string, value: string | null }>, acceptedStatus: Array<{ from: number, to: number }> }
      | { __typename: 'IcmpConfig', timeoutMs: number, ipVersion: IpVersion }
      | { __typename: 'PushConfig', pushPath: string }
      | { __typename: 'SnmpConfig', port: number, version: SnmpVersion, oid: string, expected: string | null, username: string | null, timeoutMs: number }
      | { __typename: 'SystemdConfig', unit: string, timeoutMs: number }
      | { __typename: 'TailscalePingConfig', target: string | null, timeoutMs: number }
      | { __typename: 'TcpConfig', port: number, timeoutMs: number }
      | { __typename: 'TlsConfig', port: number, serverName: string | null, timeoutMs: number }
     } };

export type DeleteCheckMutationVariables = Exact<{
  id: string;
}>;


export type DeleteCheckMutation = { deleteCheck: string };

export type SetCheckPausedMutationVariables = Exact<{
  id: string;
  paused: boolean;
}>;


export type SetCheckPausedMutation = { setCheckPaused: { id: string, type: CheckType, name: string, intervalSeconds: number, retries: number, retryIntervalSeconds: number, degradedThresholdMs: number, invert: boolean, paused: boolean, status: Status, certificateDaysLeft: number | null, domainDaysLeft: number | null, parent: { id: string } | null, lastHeartbeat: { at: string, status: Status, responseTimeMs: number | null, message: string | null } | null, config:
      | { __typename: 'DnsConfig', name: string, recordType: DnsRecordType, resolver: string | null, expected: string | null }
      | { __typename: 'DockerConfig', container: string, timeoutMs: number }
      | { __typename: 'DomainExpiryConfig', domain: string, warnDays: number, timeoutMs: number }
      | { __typename: 'GroupConfig', children: Array<{ id: string, name: string }> }
      | { __typename: 'HttpConfig', url: string, method: HttpMethod, body: string | null, maxRedirects: number, keyword: string | null, jsonQuery: string | null, jsonExpected: string | null, authKind: HttpAuthKind, verifyTls: boolean, timeoutMs: number, headers: Array<{ name: string, value: string | null }>, acceptedStatus: Array<{ from: number, to: number }> }
      | { __typename: 'IcmpConfig', timeoutMs: number, ipVersion: IpVersion }
      | { __typename: 'PushConfig', pushPath: string }
      | { __typename: 'SnmpConfig', port: number, version: SnmpVersion, oid: string, expected: string | null, username: string | null, timeoutMs: number }
      | { __typename: 'SystemdConfig', unit: string, timeoutMs: number }
      | { __typename: 'TailscalePingConfig', target: string | null, timeoutMs: number }
      | { __typename: 'TcpConfig', port: number, timeoutMs: number }
      | { __typename: 'TlsConfig', port: number, serverName: string | null, timeoutMs: number }
     } };

export type CheckNotificationsQueryVariables = Exact<{
  id: string;
}>;


export type CheckNotificationsQuery = { check: { notifications: { resendEveryBeats: number, channels: Array<{ id: string }> } } | null };

export type SetCheckNotificationsMutationVariables = Exact<{
  checkId: string;
  input: CheckNotificationsInput;
}>;


export type SetCheckNotificationsMutation = { setCheckNotifications: { resendEveryBeats: number, channels: Array<{ id: string }> } };

export type CodeBotFieldsFragment = { id: string, name: string, handle: string, program: AgentThreadLaunchProgram, projectId: string, repositoryId: string, instructions: string, events: Array<BotEventKind>, workers: number, workerCaution: number, state: BotState, reason: BotReason | null, reasonUntil: string | null, nextAt: string | null, upcoming: Array<string>, activeRun: string | null, activeWorkers: number, skippedWhilePaused: number, hubLoadWarning: boolean, revision: number, createdAt: string, changedAt: string, place: { anyDevice: boolean, deviceId: string | null, folder: string | null }, schedule: { time: string | null, days: Array<BotWeekday>, everyHours: number | null, timeZone: string } | null, askers: Array<{ account: string, login: string | null }>, terms: { confirmedAt: string, revision: number, program: AgentThreadLaunchProgram, place: { anyDevice: boolean, deviceId: string | null, folder: string | null } } | null };

export type CodeBotTriggerFieldsFragment = { id: string, bot: string, kind: BotTriggerKind, reference: string, repositoryId: string | null, author: string | null, authorLogin: string | null, at: string, outcome: BotTriggerOutcome, reason: BotReason | null, thread: string | null };

export type CodeBotsQueryVariables = Exact<{ [key: string]: never; }>;


export type CodeBotsQuery = { bots: Array<{ id: string, name: string, handle: string, program: AgentThreadLaunchProgram, projectId: string, repositoryId: string, instructions: string, events: Array<BotEventKind>, workers: number, workerCaution: number, state: BotState, reason: BotReason | null, reasonUntil: string | null, nextAt: string | null, upcoming: Array<string>, activeRun: string | null, activeWorkers: number, skippedWhilePaused: number, hubLoadWarning: boolean, revision: number, createdAt: string, changedAt: string, place: { anyDevice: boolean, deviceId: string | null, folder: string | null }, schedule: { time: string | null, days: Array<BotWeekday>, everyHours: number | null, timeZone: string } | null, askers: Array<{ account: string, login: string | null }>, terms: { confirmedAt: string, revision: number, program: AgentThreadLaunchProgram, place: { anyDevice: boolean, deviceId: string | null, folder: string | null } } | null }>, devices: { edges: Array<{ node: { id: string, name: string } }> } };

export type CodeBotTriggersQueryVariables = Exact<{
  bot: string;
}>;


export type CodeBotTriggersQuery = { botTriggers: { nodes: Array<{ id: string, bot: string, kind: BotTriggerKind, reference: string, repositoryId: string | null, author: string | null, authorLogin: string | null, at: string, outcome: BotTriggerOutcome, reason: BotReason | null, thread: string | null }> } };

export type CodeHubRunnerQueryVariables = Exact<{ [key: string]: never; }>;


export type CodeHubRunnerQuery = { hubRunner: { state: HubRunnerState, version: string | null, slots: number, activeRuns: number, memoryMib: number | null, processors: number | null, seenAt: string | null, egress: HubRunnerEgress, programs: Array<{ program: AgentThreadLaunchProgram, version: string, installed: boolean }> } };

export type CodeHubSignInsQueryVariables = Exact<{ [key: string]: never; }>;


export type CodeHubSignInsQuery = { hubAgentSignIns: Array<{ program: AgentThreadLaunchProgram, deviceId: string, copiedAt: string }> };

export type CodeSignInSourcesQueryVariables = Exact<{
  program?: AgentThreadLaunchProgram | null | undefined;
}>;


export type CodeSignInSourcesQuery = { agentSignInSources: Array<{ deviceId: string, program: AgentThreadLaunchProgram, state: AgentSignInState, copy: AgentSignInCopy, reportedAt: string }> };

export type CodeBotChoicesQueryVariables = Exact<{ [key: string]: never; }>;


export type CodeBotChoicesQuery = { projects: { edges: Array<{ node: { id: string, name: string, group: { id: string, name: string } | null, repositories: Array<{ id: string, fullName: string, archived: boolean, gone: boolean }> } }> }, devices: { edges: Array<{ node: { id: string, name: string, os: OperatingSystem, status: Status } }> }, agentThreadStartTargets: Array<{ device: string, project: string, folder: string, program: AgentThreadLaunchProgram, expiresAt: string }> };

export type CodeBotImportPreviewQueryVariables = Exact<{
  input: BotImportInput;
}>;


export type CodeBotImportPreviewQuery = { botImportPreview: { drafts: Array<{ origin: string, name: string, program: AgentThreadLaunchProgram, instructions: string, events: Array<BotEventKind>, leftOut: Array<string>, schedule: { time: string | null, days: Array<BotWeekday>, everyHours: number | null, timeZone: string } | null }>, skipped: Array<{ origin: string, reason: string }> } };

export type CodeBotExportQueryVariables = Exact<{
  id: string;
}>;


export type CodeBotExportQuery = { botExport: string };

export type CodeBotMakeMutationVariables = Exact<{
  input: BotInput;
}>;


export type CodeBotMakeMutation = { makeBot: { id: string, name: string, handle: string, program: AgentThreadLaunchProgram, projectId: string, repositoryId: string, instructions: string, events: Array<BotEventKind>, workers: number, workerCaution: number, state: BotState, reason: BotReason | null, reasonUntil: string | null, nextAt: string | null, upcoming: Array<string>, activeRun: string | null, activeWorkers: number, skippedWhilePaused: number, hubLoadWarning: boolean, revision: number, createdAt: string, changedAt: string, place: { anyDevice: boolean, deviceId: string | null, folder: string | null }, schedule: { time: string | null, days: Array<BotWeekday>, everyHours: number | null, timeZone: string } | null, askers: Array<{ account: string, login: string | null }>, terms: { confirmedAt: string, revision: number, program: AgentThreadLaunchProgram, place: { anyDevice: boolean, deviceId: string | null, folder: string | null } } | null } };

export type CodeBotChangeMutationVariables = Exact<{
  id: string;
  revision: number;
  input: BotInput;
}>;


export type CodeBotChangeMutation = { changeBot: { id: string, name: string, handle: string, program: AgentThreadLaunchProgram, projectId: string, repositoryId: string, instructions: string, events: Array<BotEventKind>, workers: number, workerCaution: number, state: BotState, reason: BotReason | null, reasonUntil: string | null, nextAt: string | null, upcoming: Array<string>, activeRun: string | null, activeWorkers: number, skippedWhilePaused: number, hubLoadWarning: boolean, revision: number, createdAt: string, changedAt: string, place: { anyDevice: boolean, deviceId: string | null, folder: string | null }, schedule: { time: string | null, days: Array<BotWeekday>, everyHours: number | null, timeZone: string } | null, askers: Array<{ account: string, login: string | null }>, terms: { confirmedAt: string, revision: number, program: AgentThreadLaunchProgram, place: { anyDevice: boolean, deviceId: string | null, folder: string | null } } | null } };

export type CodeBotConfirmMutationVariables = Exact<{
  id: string;
  revision: number;
  hubLoad: boolean;
}>;


export type CodeBotConfirmMutation = { confirmBotTerms: { id: string, name: string, handle: string, program: AgentThreadLaunchProgram, projectId: string, repositoryId: string, instructions: string, events: Array<BotEventKind>, workers: number, workerCaution: number, state: BotState, reason: BotReason | null, reasonUntil: string | null, nextAt: string | null, upcoming: Array<string>, activeRun: string | null, activeWorkers: number, skippedWhilePaused: number, hubLoadWarning: boolean, revision: number, createdAt: string, changedAt: string, place: { anyDevice: boolean, deviceId: string | null, folder: string | null }, schedule: { time: string | null, days: Array<BotWeekday>, everyHours: number | null, timeZone: string } | null, askers: Array<{ account: string, login: string | null }>, terms: { confirmedAt: string, revision: number, program: AgentThreadLaunchProgram, place: { anyDevice: boolean, deviceId: string | null, folder: string | null } } | null } };

export type CodeBotPauseMutationVariables = Exact<{
  id: string;
}>;


export type CodeBotPauseMutation = { pauseBot: { id: string, name: string, handle: string, program: AgentThreadLaunchProgram, projectId: string, repositoryId: string, instructions: string, events: Array<BotEventKind>, workers: number, workerCaution: number, state: BotState, reason: BotReason | null, reasonUntil: string | null, nextAt: string | null, upcoming: Array<string>, activeRun: string | null, activeWorkers: number, skippedWhilePaused: number, hubLoadWarning: boolean, revision: number, createdAt: string, changedAt: string, place: { anyDevice: boolean, deviceId: string | null, folder: string | null }, schedule: { time: string | null, days: Array<BotWeekday>, everyHours: number | null, timeZone: string } | null, askers: Array<{ account: string, login: string | null }>, terms: { confirmedAt: string, revision: number, program: AgentThreadLaunchProgram, place: { anyDevice: boolean, deviceId: string | null, folder: string | null } } | null } };

export type CodeBotResumeMutationVariables = Exact<{
  id: string;
}>;


export type CodeBotResumeMutation = { resumeBot: { id: string, name: string, handle: string, program: AgentThreadLaunchProgram, projectId: string, repositoryId: string, instructions: string, events: Array<BotEventKind>, workers: number, workerCaution: number, state: BotState, reason: BotReason | null, reasonUntil: string | null, nextAt: string | null, upcoming: Array<string>, activeRun: string | null, activeWorkers: number, skippedWhilePaused: number, hubLoadWarning: boolean, revision: number, createdAt: string, changedAt: string, place: { anyDevice: boolean, deviceId: string | null, folder: string | null }, schedule: { time: string | null, days: Array<BotWeekday>, everyHours: number | null, timeZone: string } | null, askers: Array<{ account: string, login: string | null }>, terms: { confirmedAt: string, revision: number, program: AgentThreadLaunchProgram, place: { anyDevice: boolean, deviceId: string | null, folder: string | null } } | null } };

export type CodeBotStopMutationVariables = Exact<{
  id: string;
}>;


export type CodeBotStopMutation = { stopBot: { id: string, name: string, handle: string, program: AgentThreadLaunchProgram, projectId: string, repositoryId: string, instructions: string, events: Array<BotEventKind>, workers: number, workerCaution: number, state: BotState, reason: BotReason | null, reasonUntil: string | null, nextAt: string | null, upcoming: Array<string>, activeRun: string | null, activeWorkers: number, skippedWhilePaused: number, hubLoadWarning: boolean, revision: number, createdAt: string, changedAt: string, place: { anyDevice: boolean, deviceId: string | null, folder: string | null }, schedule: { time: string | null, days: Array<BotWeekday>, everyHours: number | null, timeZone: string } | null, askers: Array<{ account: string, login: string | null }>, terms: { confirmedAt: string, revision: number, program: AgentThreadLaunchProgram, place: { anyDevice: boolean, deviceId: string | null, folder: string | null } } | null } };

export type CodeBotDeleteMutationVariables = Exact<{
  id: string;
  confirm: string;
}>;


export type CodeBotDeleteMutation = { deleteBot: string };

export type CodeBotAskersMutationVariables = Exact<{
  id: string;
  revision: number;
  accounts: Array<string> | string;
}>;


export type CodeBotAskersMutation = { setBotAskers: { id: string, name: string, handle: string, program: AgentThreadLaunchProgram, projectId: string, repositoryId: string, instructions: string, events: Array<BotEventKind>, workers: number, workerCaution: number, state: BotState, reason: BotReason | null, reasonUntil: string | null, nextAt: string | null, upcoming: Array<string>, activeRun: string | null, activeWorkers: number, skippedWhilePaused: number, hubLoadWarning: boolean, revision: number, createdAt: string, changedAt: string, place: { anyDevice: boolean, deviceId: string | null, folder: string | null }, schedule: { time: string | null, days: Array<BotWeekday>, everyHours: number | null, timeZone: string } | null, askers: Array<{ account: string, login: string | null }>, terms: { confirmedAt: string, revision: number, program: AgentThreadLaunchProgram, place: { anyDevice: boolean, deviceId: string | null, folder: string | null } } | null } };

export type CodeHubSignInCopyMutationVariables = Exact<{
  program: AgentThreadLaunchProgram;
  device: string;
}>;


export type CodeHubSignInCopyMutation = { copyAgentSignInToHub: { program: AgentThreadLaunchProgram, deviceId: string, copiedAt: string } };

export type CodeHubSignInRemoveMutationVariables = Exact<{
  program: AgentThreadLaunchProgram;
}>;


export type CodeHubSignInRemoveMutation = { removeHubAgentSignIn: boolean };

export type CodeLimitsQueryVariables = Exact<{ [key: string]: never; }>;


export type CodeLimitsQuery = { agentUsage: { accounts: Array<{ key: string, shortKey: string, source: AgentSource, profile: string | null, plan: string | null, reportedAt: string, devices: Array<{ id: string, name: string }>, limits: Array<{ window: string, usedPercent: number | null, resetsAt: string | null, reached: boolean }> }> } };

export type MobileThreadSummaryFragment = { id: string, deviceId: string | null, onHub: boolean, program: string, state: string, title: string, activityAt: string, repository: string | null, question: { request: string, text: string, choices: Array<string> } | null };

export type MobileThreadInboxQueryVariables = Exact<{
  after?: string | null | undefined;
}>;


export type MobileThreadInboxQuery = { agentThreads: { nodes: Array<{ id: string, deviceId: string | null, onHub: boolean, program: string, state: string, title: string, activityAt: string, repository: string | null, question: { request: string, text: string, choices: Array<string> } | null }>, pageInfo: { hasNextPage: boolean, endCursor: string | null } } };

export type MobileThreadSnapshotQueryVariables = Exact<{
  id: string;
}>;


export type MobileThreadSnapshotQuery = { agentThread: { lastSequence: string, summary: { id: string, deviceId: string | null, onHub: boolean, program: string, state: string, title: string, activityAt: string, repository: string | null, question: { request: string, text: string, choices: Array<string> } | null }, entries: Array<{ sequence: string, content: unknown }> } | null };

export type MobileThreadSummaryRefreshQueryVariables = Exact<{
  id: string;
}>;


export type MobileThreadSummaryRefreshQuery = { agentThread: { lastSequence: string, summary: { id: string, deviceId: string | null, onHub: boolean, program: string, state: string, title: string, activityAt: string, repository: string | null, question: { request: string, text: string, choices: Array<string> } | null } } | null };

export type MobileThreadEntriesSubscriptionVariables = Exact<{
  id: string;
  afterSequence: string;
}>;


export type MobileThreadEntriesSubscription = { agentThreadEntries: { sequence: string, content: unknown } };

export type MobileLaunchReceiptFragment = { launch: string, state: AgentThreadLaunchState, cause: string | null, thread: string | null, binding: AgentThreadBinding, firstCommand: string };

export type MobileCommandReceiptFragment = { command: string, state: AgentThreadCommandState, cause: string | null };

export type MobileRemoteOperatorQueryVariables = Exact<{ [key: string]: never; }>;


export type MobileRemoteOperatorQuery = { me: { id: string } };

export type MobileHubStartMutationVariables = Exact<{
  input: AgentSessionStartInput;
}>;


export type MobileHubStartMutation = { startAgentSession: { launch: string, state: AgentThreadLaunchState, cause: string | null, thread: string | null, binding: AgentThreadBinding, firstCommand: string } };

export type MobileRemoteTargetsQueryVariables = Exact<{ [key: string]: never; }>;


export type MobileRemoteTargetsQuery = { agentThreadStartTargets: Array<{ device: string, project: string, folder: string, program: AgentThreadLaunchProgram, expiresAt: string }> };

export type MobileRemoteLaunchQueryVariables = Exact<{
  launch: string;
}>;


export type MobileRemoteLaunchQuery = { agentThreadLaunch: { launch: string, state: AgentThreadLaunchState, cause: string | null, thread: string | null, binding: AgentThreadBinding, firstCommand: string } };

export type MobileRemoteCommandQueryVariables = Exact<{
  command: string;
}>;


export type MobileRemoteCommandQuery = { agentThreadCommand: { command: string, state: AgentThreadCommandState, cause: string | null } };

export type MobileRemoteControlQueryVariables = Exact<{
  thread: string;
}>;


export type MobileRemoteControlQuery = { agentThreadControl: { thread: string, offer: { process: string, revision: number, actions: Array<AgentThreadAction>, stopTargets: Array<{ kind: AgentThreadStopKind, process: string, turn: string | null }>, requests: Array<{ kind: AgentThreadRequestKind, id: string, subject: string, details: string | null, decisions: Array<AgentThreadDecision> | null, rules: Array<{ selector: string, label: string }> | null, questions: Array<{ key: string, text: string, many: boolean, freeText: boolean, choices: Array<{ id: string, label: string }> }> | null }> } | null } };

export type MobileRemoteStartMutationVariables = Exact<{
  input: AgentThreadStartInput;
}>;


export type MobileRemoteStartMutation = { startAgentThread: { launch: string, state: AgentThreadLaunchState, cause: string | null, thread: string | null, binding: AgentThreadBinding, firstCommand: string } };

export type MobileRemotePromptMutationVariables = Exact<{
  input: AgentThreadPromptInput;
}>;


export type MobileRemotePromptMutation = { sendAgentThreadPrompt: { command: string, state: AgentThreadCommandState, cause: string | null } };

export type MobileRemoteAnswerMutationVariables = Exact<{
  input: AgentThreadAnswerInput;
}>;


export type MobileRemoteAnswerMutation = { answerAgentThreadRequest: { command: string, state: AgentThreadCommandState, cause: string | null } };

export type MobileRemoteStopMutationVariables = Exact<{
  input: AgentThreadStopInput;
}>;


export type MobileRemoteStopMutation = { stopAgentThread: { command: string, state: AgentThreadCommandState, cause: string | null } };

export type CodeNodesQueryVariables = Exact<{ [key: string]: never; }>;


export type CodeNodesQuery = { devices: { edges: Array<{ node: { id: string, name: string, os: OperatingSystem, status: Status } }> } };

export type CodeNodeWorkspacesQueryVariables = Exact<{
  device: string;
}>;


export type CodeNodeWorkspacesQuery = { managedCodeWorkspaces: Array<unknown> };

export type CodeNodeEnableMutationVariables = Exact<{
  device: string;
  workspace: string;
  enabled: boolean;
}>;


export type CodeNodeEnableMutation = { setManagedCodeWorkspaceEnabled: boolean };

export type CodeNodeSubmitMutationVariables = Exact<{
  device: string;
  input: ManagedCodeInput;
}>;


export type CodeNodeSubmitMutation = { queueManagedCodeCommand: string };

export type CodeNodeReceiptQueryVariables = Exact<{
  request: string;
}>;


export type CodeNodeReceiptQuery = { managedCodeCommand: unknown };

export type CodeNodePreviewsQueryVariables = Exact<{
  device: string;
  workspace: string;
}>;


export type CodeNodePreviewsQuery = { managedCodePreviews: Array<unknown> };

export type CodeNodeOpenPreviewMutationVariables = Exact<{
  device: string;
  input: ManagedCodePreviewInput;
}>;


export type CodeNodeOpenPreviewMutation = { openManagedCodePreview: unknown };

export type CodeNodeClosePreviewMutationVariables = Exact<{
  endpoint: string;
}>;


export type CodeNodeClosePreviewMutation = { closeManagedCodePreview: boolean };

export type CodeNodePreviewHandoffMutationVariables = Exact<{
  endpoint: string;
}>;


export type CodeNodePreviewHandoffMutation = { managedCodePreviewHandoff: unknown };

export type CodeWorkspaceInventoryQueryVariables = Exact<{
  device: string;
}>;


export type CodeWorkspaceInventoryQuery = { managedNodeWorkspaces: unknown };

export type CodeWorkspaceReceiptQueryVariables = Exact<{
  request: string;
}>;


export type CodeWorkspaceReceiptQuery = { managedWorkspaceRequest: unknown };

export type CodeWorkspaceSubmitMutationVariables = Exact<{
  device: string;
  input: ManagedWorkspaceInput;
}>;


export type CodeWorkspaceSubmitMutation = { queueManagedWorkspaceRequest: string };

export type CodeWorkspaceRepositoriesQueryVariables = Exact<{
  after?: string | null | undefined;
}>;


export type CodeWorkspaceRepositoriesQuery = { projects: { edges: Array<{ node: { repositories: Array<{ id: string, fullName: string, private: boolean, archived: boolean, leftOut: boolean, gone: boolean, access: RepositoryAccess }> } }>, pageInfo: { hasNextPage: boolean, endCursor: string | null } } };

export type CodeNodeProviderLoginSubscriptionVariables = Exact<{
  device: string;
  workspace: string;
  generation: string;
  provider?: string | null | undefined;
}>;


export type CodeNodeProviderLoginSubscription = { managedCodeProviderLogin: unknown };

export type CodeNodeProviderReplyMutationVariables = Exact<{
  session: string;
  code: string;
}>;


export type CodeNodeProviderReplyMutation = { replyManagedCodeProviderLogin: boolean };

export type CodeMobileInventoryQueryVariables = Exact<{ [key: string]: never; }>;


export type CodeMobileInventoryQuery = { capabilities: Array<{ device: { id: string }, mobileTools: { receivedAt: string, apple: { simulatorRuntimes: { state: MobileInventoryState, entries: Array<{ identifier: string, version: string, available: boolean }> | null }, deviceTypes: { state: MobileInventoryState, entries: Array<{ identifier: string }> | null } }, android: { sdkPackages: { state: MobileInventoryState, entries: Array<{ path: string, revision: string }> | null }, emulator: { state: MobileInventoryState, version: string | null } } } | null }> };

export type CodeInboxNodesQueryVariables = Exact<{
  after?: string | null | undefined;
}>;


export type CodeInboxNodesQuery = { devices: { pageInfo: { hasNextPage: boolean, endCursor: string | null }, edges: Array<{ node: { id: string, name: string, os: OperatingSystem, distribution: string | null, status: Status } }> } };

export type CodeSessionFieldsFragment = { id: string, deviceId: string, program: string, sessionId: string, repository: string | null, title: string, startedAt: string, activityAt: string, importedAt: string | null, listed: boolean };

export type CodeSessionReferencesQueryVariables = Exact<{
  imported?: boolean | null | undefined;
  first: number;
  after?: string | null | undefined;
}>;


export type CodeSessionReferencesQuery = { agentSessionReferences: { nodes: Array<{ id: string, deviceId: string, program: string, sessionId: string, repository: string | null, title: string, startedAt: string, activityAt: string, importedAt: string | null, listed: boolean }>, pageInfo: { hasNextPage: boolean, endCursor: string | null } }, devices: { edges: Array<{ node: { id: string, name: string } }> } };

export type CodeSessionContentQueryVariables = Exact<{
  id: string;
  after?: string | null | undefined;
}>;


export type CodeSessionContentQuery = { agentSessionContent: { state: AgentSessionReadState, more: boolean, reference: { id: string, deviceId: string, program: string, sessionId: string, repository: string | null, title: string, startedAt: string, activityAt: string, importedAt: string | null, listed: boolean }, entries: Array<{ sequence: string, content: unknown }> } | null };

export type CodeSessionStartChoicesQueryVariables = Exact<{ [key: string]: never; }>;


export type CodeSessionStartChoicesQuery = { agentThreadStartTargets: Array<{ device: string, project: string, folder: string, program: AgentThreadLaunchProgram, expiresAt: string }>, projects: { edges: Array<{ node: { id: string, name: string, group: { id: string, name: string } | null, repositories: Array<{ id: string, fullName: string, archived: boolean, gone: boolean }> } }> }, devices: { edges: Array<{ node: { id: string, name: string, os: OperatingSystem, status: Status } }> } };

export type CodeSessionImportMutationVariables = Exact<{
  reference: string;
}>;


export type CodeSessionImportMutation = { importAgentSession: { id: string, deviceId: string, program: string, sessionId: string, repository: string | null, title: string, startedAt: string, activityAt: string, importedAt: string | null, listed: boolean } };

export type CodeSessionForgetMutationVariables = Exact<{
  reference: string;
}>;


export type CodeSessionForgetMutation = { removeAgentSessionImport: boolean };

export type CodeSessionStartMutationVariables = Exact<{
  input: AgentSessionStartInput;
}>;


export type CodeSessionStartMutation = { startAgentSession: { launch: string, state: AgentThreadLaunchState, cause: string | null, thread: string | null } };

export type QueueContainerActionMutationVariables = Exact<{
  input: ContainerActionInput;
}>;


export type QueueContainerActionMutation = { queueContainerAction: { id: string, state: string, reason: string | null } };

export type ContainerActionStatusQueryVariables = Exact<{
  id: string;
}>;


export type ContainerActionStatusQuery = { containerAction: { id: string, state: string, reason: string | null } | null };

export type ContainersQueryVariables = Exact<{
  deviceId: string;
}>;


export type ContainersQuery = { containers: Array<{ id: string, actionsAvailable: boolean, managedApplicationId: string | null, name: string, image: string, state: ContainerState, status: string, health: ContainerHealth, ports: Array<string>, createdAt: string | null, composeProject: string | null, composeService: string | null, composeWorkingDir: string | null, composeFiles: Array<string>, composeProjectState: ComposeProjectState | null, composeAdopted: boolean | null, composeAdoptedWorkingDir: string | null, composeAdoptedFiles: Array<string> }> };

export type ContainerInventoryFragment = { id: string, actionsAvailable: boolean, managedApplicationId: string | null, name: string, image: string, state: ContainerState, status: string, health: ContainerHealth, ports: Array<string>, createdAt: string | null, composeProject: string | null, composeService: string | null, composeWorkingDir: string | null, composeFiles: Array<string>, composeProjectState: ComposeProjectState | null, composeAdopted: boolean | null, composeAdoptedWorkingDir: string | null, composeAdoptedFiles: Array<string> };

export type ContainersWithUsageQueryVariables = Exact<{
  deviceId: string;
}>;


export type ContainersWithUsageQuery = { containers: Array<{ id: string, actionsAvailable: boolean, managedApplicationId: string | null, name: string, image: string, state: ContainerState, status: string, health: ContainerHealth, ports: Array<string>, createdAt: string | null, composeProject: string | null, composeService: string | null, composeWorkingDir: string | null, composeFiles: Array<string>, composeProjectState: ComposeProjectState | null, composeAdopted: boolean | null, composeAdoptedWorkingDir: string | null, composeAdoptedFiles: Array<string>, usage: { cpuPercent: number | null, memoryBytes: number, memoryLimitBytes: number | null, at: string } | null }> };

export type ContainerLogQueryVariables = Exact<{
  deviceId: string;
  containerId: string;
  lines?: number | null | undefined;
}>;


export type ContainerLogQuery = { containerLog: { cut: boolean, lines: Array<{ at: string | null, text: string }> } };

export type ContainerDetailQueryVariables = Exact<{
  deviceId: string;
  containerId: string;
}>;


export type ContainerDetailQuery = { containerDetail: { id: string, name: string, image: string, imageId: string, command: Array<string>, workingDir: string, user: string, restartPolicy: string, state: ContainerState, exitCode: number, startedAt: string | null, finishedAt: string | null, restartCount: number, health: ContainerHealth, failingStreak: number, environmentNames: Array<string>, healthCheck: { test: Array<string>, intervalSeconds: number | null } | null, lastHealthRun: { endedAt: string | null, exitCode: number } | null, mounts: Array<{ type: string, name: string | null, source: string, destination: string, readOnly: boolean }>, networks: Array<{ network: string, ipv4: string | null, ipv6: string | null, gateway: string | null, macAddress: string | null }>, labels: Array<{ name: string, value: string }>, processes: Array<{ pid: number, user: string | null, command: string }> } };

export type ContainerStorageQueryVariables = Exact<{
  deviceId: string;
}>;


export type ContainerStorageQuery = { containerStorage: { images: Array<{ id: string, repository: string | null, tag: string | null, size: string, sharedSize: string, uniqueSize: string, created: string, containerCount: number | null, containers: Array<string> }>, volumes: Array<{ name: string, driver: string, size: string, containerCount: number | null, containers: Array<string> }>, usage: Array<{ type: string, totalCount: number, activeCount: number, size: string, reclaimable: string }> } };

export type ContainerNetworksQueryVariables = Exact<{
  deviceId: string;
}>;


export type ContainerNetworksQuery = { containerNetworks: Array<{ id: string, name: string, driver: string, scope: string, internal: boolean, containers: Array<string> }> };

export type ContainerImageUpdatesQueryVariables = Exact<{
  deviceId: string;
}>;


export type ContainerImageUpdatesQuery = { containerImageUpdates: Array<{ containerId: string, container: string, image: string, state: ContainerImageUpdateState, reason: ContainerImageUpdateReason | null, localDigest: string | null, registryDigest: string | null }> };

export type StartContainerFollowMutationVariables = Exact<{
  deviceId: string;
  containerId: string;
  requestId: string;
  tail: number;
}>;


export type StartContainerFollowMutation = { startContainerFollow: { followId: string, deviceId: string, containerId: string, state: ContainerFollowState, expiresAt: string, reason: ContainerFollowEnd | null } };

export type ContainerFollowStatusQueryVariables = Exact<{
  requestId: string;
}>;


export type ContainerFollowStatusQuery = { containerFollowStatus: { followId: string, deviceId: string, containerId: string, state: ContainerFollowState, expiresAt: string, reason: ContainerFollowEnd | null } | null };

export type ContainerFollowPageMutationVariables = Exact<{
  followId: string;
  after?: string | null | undefined;
}>;


export type ContainerFollowPageMutation = { pageContainerFollow: { nextCursor: string | null, receipt: { followId: string, deviceId: string, containerId: string, state: ContainerFollowState, expiresAt: string, reason: ContainerFollowEnd | null }, entries: Array<{ sequence: string, text: string, cut: boolean }>, gap: { reason: ContainerFollowGapReason, earliestSequence: string | null } | null } | null };

export type StopContainerFollowMutationVariables = Exact<{
  followId: string;
}>;


export type StopContainerFollowMutation = { stopContainerFollow: { followId: string, state: ContainerFollowState, reason: ContainerFollowEnd | null } | null };

export type ContainerInventorySummaryQueryVariables = Exact<{
  deviceId: string;
}>;


export type ContainerInventorySummaryQuery = { containers: Array<{ name: string, image: string, ports: Array<string>, createdAt: string | null, managedApplicationId: string | null, containerId: string, observedState: ContainerState, observedHealth: ContainerHealth }> };

export type DeviceHostsQueryVariables = Exact<{
  after?: string | null | undefined;
}>;


export type DeviceHostsQuery = { devices: { pageInfo: { hasNextPage: boolean, endCursor: string | null }, edges: Array<{ node: { id: string, name: string, host: string, metricsSource: MetricsSource } }> } };

export type DeviceNamesQueryVariables = Exact<{
  after?: string | null | undefined;
}>;


export type DeviceNamesQuery = { devices: { pageInfo: { hasNextPage: boolean, endCursor: string | null }, edges: Array<{ node: { id: string, name: string } }> } };

export type DevicesQueryVariables = Exact<{
  filter?: DeviceFilter | null | undefined;
  sort?: DeviceSort | null | undefined;
  first?: number | null | undefined;
  after?: string | null | undefined;
}>;


export type DevicesQuery = { devices: { totalCount: number, pageInfo: { hasNextPage: boolean, endCursor: string | null }, edges: Array<{ node: { id: string, name: string, host: string, ip: string | null, kind: string, tags: Array<string>, maintenance: boolean, status: Status, uptime: number | null, os: OperatingSystem, distribution: string | null, macAddress: string | null, metricsSource: MetricsSource, accessWarnings: Array<AccessWarning>, readings: { at: string, cpuPercent: number | null, memoryPercent: number | null, diskPercent: number | null, diskMount: string | null, otherDrives: number, vramPercent: number | null, vramGpu: { index: number, name: string, vendor: GpuVendor, hasVram: boolean } | null } | null, batteries: Array<{ name: string, state: BatteryState }>, webInterfaces: Array<{ id: string, deviceId: string, label: string, url: string, openIn: OpenIn, pinnedFingerprintSha256: string | null, pinnedAt: string | null }>, rdp: { enabled: boolean }, vnc: { enabled: boolean, username: string | null }, ssh: { enabled: boolean, hostKey: { fingerprintSha256: string } | null }, checks: Array<{ id: string, name: string, status: Status, paused: boolean, heartbeats: { edges: Array<{ node: { at: string, status: Status, responseTimeMs: number | null, message: string | null } }> } }> } }> } };

export type TagsQueryVariables = Exact<{ [key: string]: never; }>;


export type TagsQuery = { tags: Array<string> };

export type DeviceStatusChangedSubscriptionVariables = Exact<{ [key: string]: never; }>;


export type DeviceStatusChangedSubscription = { deviceStatusChanged: { deviceId: string, status: Status, at: string } };

export type CardReadingsAddedSubscriptionVariables = Exact<{ [key: string]: never; }>;


export type CardReadingsAddedSubscription = { metricsAdded: { deviceId: string, readings: { at: string, cpuPercent: number | null, memoryPercent: number | null, diskPercent: number | null, diskMount: string | null, otherDrives: number, vramPercent: number | null, vramGpu: { index: number, name: string, vendor: GpuVendor, hasVram: boolean } | null } } };

export type DeviceDetailFieldsFragment = { id: string, name: string, host: string, ip: string | null, kind: string, os: OperatingSystem, distribution: string | null, tags: Array<string>, maintenance: boolean, status: Status, macAddress: string | null, metricsSource: MetricsSource, metricsStale: boolean, daemonVersion: string | null, daemonNeed: DaemonNeed | null, sessionLimit: number | null, accessWarnings: Array<AccessWarning>, day: number | null, week: number | null, month: number | null, site: { id: string, name: string }, ssh: { enabled: boolean, port: number, username: string, auth: SshAuth, credentialStored: boolean, hostKey: { algorithm: string, fingerprintSha256: string, firstSeenAt: string } | null }, rdp: { enabled: boolean, port: number, username: string, domain: string | null, security: RdpSecurity, ignoreCertificate: boolean, resizeMethod: RdpResizeMethod, audioOut: boolean, microphone: boolean, sharedDrive: boolean, credentialStored: boolean, serverCertificate: { fingerprintSha256: string, subject: string | null, notAfter: string | null, firstSeenAt: string } | null }, vnc: { enabled: boolean, port: number, username: string | null, credentialStored: boolean, credentialSource: VncCredentialSource | null, serverCertificate: { fingerprintSha256: string, subject: string | null, notAfter: string | null, firstSeenAt: string } | null }, transfer: { upload: boolean, download: boolean, copy: boolean, paste: boolean }, webInterfaces: Array<{ id: string, deviceId: string, label: string, url: string, openIn: OpenIn, pinnedFingerprintSha256: string | null, pinnedAt: string | null }>, webInterfaceSuggestions: Array<{ checkId: string, url: string, label: string }> };

export type CardReadingsFragment = { at: string, cpuPercent: number | null, memoryPercent: number | null, diskPercent: number | null, diskMount: string | null, otherDrives: number, vramPercent: number | null, vramGpu: { index: number, name: string, vendor: GpuVendor, hasVram: boolean } | null };

export type DeviceQueryVariables = Exact<{
  id: string;
}>;


export type DeviceQuery = { device: { id: string, name: string, host: string, ip: string | null, kind: string, os: OperatingSystem, distribution: string | null, tags: Array<string>, maintenance: boolean, status: Status, macAddress: string | null, metricsSource: MetricsSource, metricsStale: boolean, daemonVersion: string | null, daemonNeed: DaemonNeed | null, sessionLimit: number | null, accessWarnings: Array<AccessWarning>, day: number | null, week: number | null, month: number | null, site: { id: string, name: string }, ssh: { enabled: boolean, port: number, username: string, auth: SshAuth, credentialStored: boolean, hostKey: { algorithm: string, fingerprintSha256: string, firstSeenAt: string } | null }, rdp: { enabled: boolean, port: number, username: string, domain: string | null, security: RdpSecurity, ignoreCertificate: boolean, resizeMethod: RdpResizeMethod, audioOut: boolean, microphone: boolean, sharedDrive: boolean, credentialStored: boolean, serverCertificate: { fingerprintSha256: string, subject: string | null, notAfter: string | null, firstSeenAt: string } | null }, vnc: { enabled: boolean, port: number, username: string | null, credentialStored: boolean, credentialSource: VncCredentialSource | null, serverCertificate: { fingerprintSha256: string, subject: string | null, notAfter: string | null, firstSeenAt: string } | null }, transfer: { upload: boolean, download: boolean, copy: boolean, paste: boolean }, webInterfaces: Array<{ id: string, deviceId: string, label: string, url: string, openIn: OpenIn, pinnedFingerprintSha256: string | null, pinnedAt: string | null }>, webInterfaceSuggestions: Array<{ checkId: string, url: string, label: string }> } | null };

export type SitesQueryVariables = Exact<{ [key: string]: never; }>;


export type SitesQuery = { sites: Array<{ id: string, name: string, subnet: string }> };

export type CreateSiteMutationVariables = Exact<{
  name: string;
  subnet: string;
}>;


export type CreateSiteMutation = { createSite: { id: string, name: string, subnet: string } };

export type CreateDeviceMutationVariables = Exact<{
  input: CreateDeviceInput;
}>;


export type CreateDeviceMutation = { createDevice: { id: string, name: string, host: string, ip: string | null, kind: string, os: OperatingSystem, distribution: string | null, tags: Array<string>, maintenance: boolean, status: Status, macAddress: string | null, metricsSource: MetricsSource, metricsStale: boolean, daemonVersion: string | null, daemonNeed: DaemonNeed | null, sessionLimit: number | null, accessWarnings: Array<AccessWarning>, day: number | null, week: number | null, month: number | null, site: { id: string, name: string }, ssh: { enabled: boolean, port: number, username: string, auth: SshAuth, credentialStored: boolean, hostKey: { algorithm: string, fingerprintSha256: string, firstSeenAt: string } | null }, rdp: { enabled: boolean, port: number, username: string, domain: string | null, security: RdpSecurity, ignoreCertificate: boolean, resizeMethod: RdpResizeMethod, audioOut: boolean, microphone: boolean, sharedDrive: boolean, credentialStored: boolean, serverCertificate: { fingerprintSha256: string, subject: string | null, notAfter: string | null, firstSeenAt: string } | null }, vnc: { enabled: boolean, port: number, username: string | null, credentialStored: boolean, credentialSource: VncCredentialSource | null, serverCertificate: { fingerprintSha256: string, subject: string | null, notAfter: string | null, firstSeenAt: string } | null }, transfer: { upload: boolean, download: boolean, copy: boolean, paste: boolean }, webInterfaces: Array<{ id: string, deviceId: string, label: string, url: string, openIn: OpenIn, pinnedFingerprintSha256: string | null, pinnedAt: string | null }>, webInterfaceSuggestions: Array<{ checkId: string, url: string, label: string }> } };

export type UpdateDeviceMutationVariables = Exact<{
  id: string;
  input: UpdateDeviceInput;
}>;


export type UpdateDeviceMutation = { updateDevice: { id: string, name: string, host: string, ip: string | null, kind: string, os: OperatingSystem, distribution: string | null, tags: Array<string>, maintenance: boolean, status: Status, macAddress: string | null, metricsSource: MetricsSource, metricsStale: boolean, daemonVersion: string | null, daemonNeed: DaemonNeed | null, sessionLimit: number | null, accessWarnings: Array<AccessWarning>, day: number | null, week: number | null, month: number | null, site: { id: string, name: string }, ssh: { enabled: boolean, port: number, username: string, auth: SshAuth, credentialStored: boolean, hostKey: { algorithm: string, fingerprintSha256: string, firstSeenAt: string } | null }, rdp: { enabled: boolean, port: number, username: string, domain: string | null, security: RdpSecurity, ignoreCertificate: boolean, resizeMethod: RdpResizeMethod, audioOut: boolean, microphone: boolean, sharedDrive: boolean, credentialStored: boolean, serverCertificate: { fingerprintSha256: string, subject: string | null, notAfter: string | null, firstSeenAt: string } | null }, vnc: { enabled: boolean, port: number, username: string | null, credentialStored: boolean, credentialSource: VncCredentialSource | null, serverCertificate: { fingerprintSha256: string, subject: string | null, notAfter: string | null, firstSeenAt: string } | null }, transfer: { upload: boolean, download: boolean, copy: boolean, paste: boolean }, webInterfaces: Array<{ id: string, deviceId: string, label: string, url: string, openIn: OpenIn, pinnedFingerprintSha256: string | null, pinnedAt: string | null }>, webInterfaceSuggestions: Array<{ checkId: string, url: string, label: string }> } };

export type DeleteDeviceMutationVariables = Exact<{
  id: string;
}>;


export type DeleteDeviceMutation = { deleteDevice: string };

export type SetSshCredentialMutationVariables = Exact<{
  deviceId: string;
  credential: SshCredentialInput;
}>;


export type SetSshCredentialMutation = { setSshCredential: { credentialStored: boolean } };

export type ClearSshCredentialMutationVariables = Exact<{
  deviceId: string;
}>;


export type ClearSshCredentialMutation = { clearSshCredential: { credentialStored: boolean } };

export type ClearRdpCredentialMutationVariables = Exact<{
  deviceId: string;
}>;


export type ClearRdpCredentialMutation = { clearRdpCredential: { credentialStored: boolean } };

export type ClearVncCredentialMutationVariables = Exact<{
  deviceId: string;
}>;


export type ClearVncCredentialMutation = { clearVncCredential: { credentialStored: boolean } };

export type DeviceBeatsQueryVariables = Exact<{
  deviceId: string;
}>;


export type DeviceBeatsQuery = { device: { id: string, checks: Array<{ id: string, heartbeats: { edges: Array<{ node: { at: string, status: Status, responseTimeMs: number | null } }> } }> } | null };

export type DevicePolicyQueryVariables = Exact<{
  id: string;
}>;


export type DevicePolicyQuery = { device: { sessionLimit: number | null } | null };

export type SetDevicePolicyMutationVariables = Exact<{
  id: string;
  input: UpdateDeviceInput;
}>;


export type SetDevicePolicyMutation = { updateDevice: { sessionLimit: number | null } };

export type SetUpScreenSharingMutationVariables = Exact<{
  deviceId: string;
}>;


export type SetUpScreenSharingMutation = { setUpScreenSharing: { state: ScreenSharingSetupState, message: string | null } };

export type ScreenSharingSetupOfQueryVariables = Exact<{
  id: string;
}>;


export type ScreenSharingSetupOfQuery = { device: { screenSharingSetup: { state: ScreenSharingSetupState, message: string | null } | null } | null };

export type MachineWorkQueryVariables = Exact<{
  id: string;
}>;


export type MachineWorkQuery = { device: { work: { onAtMachine: boolean, onInHub: boolean, heldOffUntil: string | null, excluded: boolean } | null } | null };

export type SetMachineWorkMutationVariables = Exact<{
  id: string;
  on: boolean;
}>;


export type SetMachineWorkMutation = { setDeviceWork: boolean };

export type SetMachineWorkExcludedMutationVariables = Exact<{
  id: string;
  excluded: boolean;
}>;


export type SetMachineWorkExcludedMutation = { setDeviceWorkExcluded: boolean };

export type EventsQueryVariables = Exact<{
  filter?: EventFilter | null | undefined;
  first?: number | null | undefined;
  after?: string | null | undefined;
}>;


export type EventsQuery = { events: { pageInfo: { hasNextPage: boolean, endCursor: string | null }, edges: Array<{ node: { id: string, at: string, severity: Severity, source: EventSource, deviceId: string | null, deviceName: string | null, message: string } }> } };

export type EventAddedSubscriptionVariables = Exact<{
  minSeverity?: Severity | null | undefined;
}>;


export type EventAddedSubscription = { eventAdded: { id: string, at: string, severity: Severity, source: EventSource, deviceId: string | null, deviceName: string | null, message: string } };

export type ExtensionsQueryVariables = Exact<{ [key: string]: never; }>;


export type ExtensionsQuery = { extensions: Array<{ key: string, name: string, built: boolean, fixed: boolean, on: boolean, needs: Array<string>, worksWith: Array<string>, neededBy: Array<string> }> };

export type SetExtensionMutationVariables = Exact<{
  key: string;
  on: boolean;
}>;


export type SetExtensionMutation = { setExtension: Array<{ key: string, name: string, built: boolean, fixed: boolean, on: boolean, needs: Array<string>, worksWith: Array<string>, neededBy: Array<string> }> };

export type HardwareProfilesQueryVariables = Exact<{ [key: string]: never; }>;


export type HardwareProfilesQuery = { hardwareProfiles: Array<{ name: string, vendor: string, pciVendor: string, firmware: Array<string>, graphicsPackages: Array<string>, reviewed: boolean, notice: string }> };

export type HubKeptCountsQueryVariables = Exact<{
  after?: string | null | undefined;
}>;


export type HubKeptCountsQuery = { devices: { totalCount: number, pageInfo: { hasNextPage: boolean, endCursor: string | null }, edges: Array<{ node: { checks: Array<{ id: string }> } }> } };

export type HostingQueueAdoptedApplyMutationVariables = Exact<{
  input: AdoptedApplyInput;
}>;


export type HostingQueueAdoptedApplyMutation = { queueAdoptedApply: { id: string, deviceId: string, project: string, action: AdoptedAction, pull: boolean, state: string, reason: string | null, health: string | null } };

export type HostingAdoptedApplyStatusQueryVariables = Exact<{
  id: string;
}>;


export type HostingAdoptedApplyStatusQuery = { adoptedApply: { id: string, deviceId: string, project: string, action: AdoptedAction, pull: boolean, state: string, reason: string | null, health: string | null } | null };

export type HostingMachinesQueryVariables = Exact<{
  after?: string | null | undefined;
  diagnose?: boolean;
}>;


export type HostingMachinesQuery = { devices: { pageInfo: { hasNextPage: boolean, endCursor: string | null }, edges: Array<{ node: { id: string, name: string, status: Status, metricsSource: MetricsSource, metricsStale: boolean, readings: { at: string, cpuPercent: number | null, memoryPercent: number | null, diskPercent: number | null, diskMount: string | null, otherDrives: number, vramPercent: number | null, vramGpu: { index: number, name: string, vendor: GpuVendor, hasVram: boolean } | null } | null, ssh: { enabled: boolean, credentialStored?: boolean, hostKey?: { __typename: 'HostKey' } | null }, work?: { onAtMachine: boolean, onInHub: boolean, heldOffUntil: string | null } | null } }> } };

export type HostingQueuePruneMutationVariables = Exact<{
  input: DockerPruneInput;
}>;


export type HostingQueuePruneMutation = { queueDockerPrune: { id: string, deviceId: string, state: string, reason: string | null, what: Array<DockerPruneMember>, removed: { containers: { count: number } | null, networks: { count: number } | null, images: { count: number } | null } | null } };

export type HostingPruneStatusQueryVariables = Exact<{
  id: string;
}>;


export type HostingPruneStatusQuery = { dockerPrune: { id: string, deviceId: string, state: string, reason: string | null, what: Array<DockerPruneMember>, removed: { containers: { count: number } | null, networks: { count: number } | null, images: { count: number } | null } | null } | null };

export type HostingQueueApplyMutationVariables = Exact<{
  input: ApplicationApplyInput;
}>;


export type HostingQueueApplyMutation = { queueApplicationApply: { id: string, applicationId: string, deviceId: string, state: string, reason: string | null, health: string | null } };

export type HostingApplyStatusQueryVariables = Exact<{
  id: string;
}>;


export type HostingApplyStatusQuery = { applicationApply: { id: string, applicationId: string, deviceId: string, state: string, reason: string | null, health: string | null } | null };

export type HostingAppliesQueryVariables = Exact<{
  deviceId: string;
}>;


export type HostingAppliesQuery = { applicationApplies: Array<{ id: string, applicationId: string, deviceId: string, state: string, reason: string | null, health: string | null }> };

export type HostingApplyLogQueryVariables = Exact<{
  id: string;
}>;


export type HostingApplyLogQuery = { applicationApply: { id: string, log: string } | null };

export type HostingApplyTargetsQueryVariables = Exact<{ [key: string]: never; }>;


export type HostingApplyTargetsQuery = { applicationApplyTargets: Array<{ id: string, name: string }> };

export type HostingQueueApplyFromRepositoryMutationVariables = Exact<{
  input: ApplicationSourceInput;
}>;


export type HostingQueueApplyFromRepositoryMutation = { queueApplicationApplyFromRepository: { id: string, applicationId: string, deviceId: string, state: string, reason: string | null, health: string | null } };

export type HostingSourceRepositoriesQueryVariables = Exact<{
  after?: string | null | undefined;
}>;


export type HostingSourceRepositoriesQuery = { projects: { edges: Array<{ node: { repositories: Array<{ id: string, fullName: string, access: RepositoryAccess, gone: boolean, leftOut: boolean }> } }>, pageInfo: { hasNextPage: boolean, endCursor: string | null } } };

export type HostingCheckComposeQueryVariables = Exact<{
  file: string;
}>;


export type HostingCheckComposeQuery = { composeFileCheck: { syntaxValid: boolean, cut: boolean, problems: Array<{ code: ComposeFileProblemCode, severity: ComposeFileProblemSeverity, line: number, column: number, serviceNumber: number | null, key: string | null }> } };

export type HostingComposeFromRunQueryVariables = Exact<{
  command: string;
}>;


export type HostingComposeFromRunQuery = { composeFromDockerRun: { composeFile: string | null, refusal: ComposeRunRefusal | null, refusedAt: number | null, notes: Array<ComposeRunNote>, notConverted: Array<string> } };

export type HostingQueueBackMutationVariables = Exact<{
  applicationId: string;
}>;


export type HostingQueueBackMutation = { queueApplicationBack: { id: string, applicationId: string, deviceId: string, state: string, reason: string | null, health: string | null, dataNotRestored: boolean | null } };

export type HostingBackStatusQueryVariables = Exact<{
  id: string;
}>;


export type HostingBackStatusQuery = { applicationBack: { id: string, applicationId: string, deviceId: string, state: string, reason: string | null, health: string | null, dataNotRestored: boolean | null } | null };

export type HostingApplicationConfigurationQueryVariables = Exact<{
  applicationId: string;
  deviceId: string;
}>;


export type HostingApplicationConfigurationQuery = { managedApplicationConfig: { applicationId: string, deviceId: string, state: ManagedApplicationConfigState, recorded: { version: string, recordedAt: string, services: Array<{ service: string, restartPolicy: { mode: ManagedApplicationRestartMode, failureLimit: string | null } | null }> } | null } | null };

export type HostingIngressInspectQueryVariables = Exact<{
  connection: string;
  request?: string | null | undefined;
}>;


export type HostingIngressInspectQuery = { hostingDomainIngress: { connectionId: string, zone: string, dnsProof: HostingIngressEvidence, originReachability: HostingIngressEvidence, certificate: HostingIngressEvidence, serving: HostingIngressEvidence, modes: Array<{ mode: HostingDomainIngressMode, available: boolean, reason: HostingIngressAvailabilityReason | null }>, current: { id: string, state: HostingIngressState, mode: HostingDomainIngressMode, revision: number | null, configurationMatches: boolean, guidanceState: HostingIngressGuidanceState, record: { kind: HostingIngressRecordKind, value: string } | null } | null, proposal: { id: string, connectionId: string, zone: string, mode: HostingDomainIngressMode, state: HostingIngressState, digest: string, expectedRevision: number | null, revision: number | null, reviewPath: string, expiresAt: string, configurationMatches: boolean, guidanceState: HostingIngressGuidanceState, record: { kind: HostingIngressRecordKind, value: string } | null } | null } | null };

export type HostingIngressPrepareMutationVariables = Exact<{
  input: HostingDomainIngressInput;
}>;


export type HostingIngressPrepareMutation = { prepareHostingDomainIngress: { id: string, connectionId: string, zone: string, mode: HostingDomainIngressMode, state: HostingIngressState, digest: string, expectedRevision: number | null, revision: number | null, reviewPath: string, expiresAt: string, configurationMatches: boolean, guidanceState: HostingIngressGuidanceState, record: { kind: HostingIngressRecordKind, value: string } | null } };

export type HostingIngressSelectMutationVariables = Exact<{
  input: HostingDomainIngressSelection;
}>;


export type HostingIngressSelectMutation = { selectHostingDomainIngress: { id: string, connectionId: string, zone: string, mode: HostingDomainIngressMode, state: HostingIngressState, digest: string, expectedRevision: number | null, revision: number | null, reviewPath: string, expiresAt: string, configurationMatches: boolean, guidanceState: HostingIngressGuidanceState, record: { kind: HostingIngressRecordKind, value: string } | null } };

export type HostingWildcardPreviewQueryVariables = Exact<{
  connection: string;
  revision: number;
}>;


export type HostingWildcardPreviewQuery = { hostingDomainWildcardPreview: { connectionId: string, zone: string, ingressRevision: number, digest: string, state: HostingWildcardPreviewState, action: HostingWildcardPreviewAction, desired: { owner: string, kind: HostingIngressRecordKind, value: string, ttlSeconds: number | null } | null, evidence: { ownership: HostingIngressEvidence, wildcard: HostingIngressEvidence, apex: HostingIngressEvidence, explicitRecords: HostingIngressEvidence, delegation: HostingIngressEvidence, originReachability: HostingIngressEvidence, certificateCoverage: HostingIngressEvidence, serving: HostingIngressEvidence } } | null };

export type HostingDomainZonesQueryVariables = Exact<{ [key: string]: never; }>;


export type HostingDomainZonesQuery = { hostingDomainZones: Array<{ id: string, zone: string | null, state: HostingDomainState }> };

export type HostingDomainStatusQueryVariables = Exact<{
  id: string;
}>;


export type HostingDomainStatusQuery = { hostingDomainStatus: { id: string, zone: string | null, proposedZone: string | null, state: HostingDomainState, expiresAt: string, reviewPath: string, selectedAt: string | null, lastVerifiedAt: string | null, account: string | null, capabilities: Array<string>, credentialExpiresAt: string | null, reconnectReason: string | null } | null };

export type PrepareHostingDomainMutationVariables = Exact<{
  input: HostingDomainInput;
}>;


export type PrepareHostingDomainMutation = { prepareHostingDomainConnection: { id: string, reviewPath: string } };

export type SelectHostingDomainZoneMutationVariables = Exact<{
  id: string;
  zone: string;
}>;


export type SelectHostingDomainZoneMutation = { selectHostingDomainZone: { id: string, zone: string | null, proposedZone: string | null, state: HostingDomainState, expiresAt: string, reviewPath: string, selectedAt: string | null, lastVerifiedAt: string | null, account: string | null, capabilities: Array<string>, credentialExpiresAt: string | null, reconnectReason: string | null } };

export type HostingApplicationWorkQueryVariables = Exact<{
  applicationId: string;
  first?: number | null | undefined;
}>;


export type HostingApplicationWorkQuery = { applicationWork: { nodes: Array<{ id: string, kind: ApplicationWorkKind, state: WorkJobState, reason: string | null, queuedAt: string, endedAt: string | null, actorName: string }>, pageInfo: { hasNextPage: boolean } } };

export type HostingComputePoliciesQueryVariables = Exact<{ [key: string]: never; }>;


export type HostingComputePoliciesQuery = { devicePolicies: Array<{ memorySharePercent: number, diskSharePercent: number, mainsOnly: boolean, idleOnly: boolean, isDefault: boolean, takesModelWork: boolean, stopReason: ModelWorkStop | null, device: { id: string }, quietHours: { start: string, end: string, timeZone: string } | null }> };

export type HostingSetComputePolicyMutationVariables = Exact<{
  deviceId: string;
  input: DevicePolicyInput;
}>;


export type HostingSetComputePolicyMutation = { setDevicePolicy: { memorySharePercent: number, diskSharePercent: number, mainsOnly: boolean, idleOnly: boolean, isDefault: boolean, takesModelWork: boolean, stopReason: ModelWorkStop | null, device: { id: string }, quietHours: { start: string, end: string, timeZone: string } | null } };

export type HostingComputePolicyFragment = { memorySharePercent: number, diskSharePercent: number, mainsOnly: boolean, idleOnly: boolean, isDefault: boolean, takesModelWork: boolean, stopReason: ModelWorkStop | null, device: { id: string }, quietHours: { start: string, end: string, timeZone: string } | null };

export type HostingMachineToolsQueryVariables = Exact<{ [key: string]: never; }>;


export type HostingMachineToolsQuery = { capabilities: Array<{ foundAt: string, device: { id: string }, tools: Array<{ name: string, usable: boolean, version: string | null, reason: NotUsableReason | null }> }> };

export type HostingApplyRecoveryPageQueryVariables = Exact<{
  input: HostingApplyRecoveryInput;
}>;


export type HostingApplyRecoveryPageQuery = { hostingApplyRecovery: { nextCursor: string | null, rows: Array<{ operationId: string, requestId: string | null, applicationId: string, deviceId: string, queuedAt: string, source: HostingApplyRecoverySource, state: WorkJobState, failure: HostingApplyRecoveryFailure | null, observedHealth: HostingObservedApplyHealth | null }> } };

export type HostingQueueRemovalMutationVariables = Exact<{
  input: ApplicationRemoveInput;
}>;


export type HostingQueueRemovalMutation = { queueApplicationRemove: { id: string, applicationId: string, deviceId: string, state: string, reason: string | null, volumes: boolean, images: boolean, removed: { containers: { count: number }, networks: { count: number }, volumes: { count: number } | null, images: { count: number } | null } | null } };

export type HostingRemovalStatusQueryVariables = Exact<{
  id: string;
}>;


export type HostingRemovalStatusQuery = { applicationRemove: { id: string, applicationId: string, deviceId: string, state: string, reason: string | null, volumes: boolean, images: boolean, removed: { containers: { count: number }, networks: { count: number }, volumes: { count: number } | null, images: { count: number } | null } | null } | null };

export type HostingRemovalMembersQueryVariables = Exact<{
  deviceId: string;
}>;


export type HostingRemovalMembersQuery = { containers: Array<{ id: string, name: string, image: string, managedApplicationId: string | null }> };

export type HostingRemovalRoutesQueryVariables = Exact<{
  applicationId: string;
}>;


export type HostingRemovalRoutesQuery = { applicationRoutes: Array<{ id: string, name: string, applicationId: string, deviceId: string }> };

export type HostingReviewQueryVariables = Exact<{
  id: string;
}>;


export type HostingReviewQuery = { hostingReview: { id: string, entryId: string, entryName: string, entryVersion: string, deviceId: string, deviceName: string, recipeRevision: string, revision: number, state: HostingRequestState, blocker: HostingReviewBlocker | null, expiresAt: string, needsOpenToNetwork: boolean, jobId: string | null, applicationId: string | null, jobState: WorkJobState | null } | null };

export type ApproveHostingReviewMutationVariables = Exact<{
  input: HostingApprovalInput;
}>;


export type ApproveHostingReviewMutation = { approveHostingRequest: { id: string, entryId: string, entryName: string, entryVersion: string, deviceId: string, deviceName: string, recipeRevision: string, revision: number, state: HostingRequestState, blocker: HostingReviewBlocker | null, expiresAt: string, needsOpenToNetwork: boolean, jobId: string | null, applicationId: string | null, jobState: WorkJobState | null } };

export type HostingInstallObservationQueryVariables = Exact<{
  id: string;
}>;


export type HostingInstallObservationQuery = { applicationApply: { id: string, applicationId: string, deviceId: string, state: string, health: string | null } | null };

export type HostingRecordedApplicationSourceQueryVariables = Exact<{
  applicationId: string;
}>;


export type HostingRecordedApplicationSourceQuery = { applicationSource: { applicationId: string, repository: string, path: string, branch: string | null, commit: string, follow: ApplicationFollow, pending: string | null, held: string | null, checkedAt: string | null, problem: string | null } | null };

export type HostingAppliedRepositorySourceQueryVariables = Exact<{
  applicationId: string;
  deviceId: string;
}>;


export type HostingAppliedRepositorySourceQuery = { applicationAppliedSource: { commit: string, settledAt: string } | null };

export type HostingVolumeDetailQueryVariables = Exact<{
  deviceId: string;
}>;


export type HostingVolumeDetailQuery = { containerStorage: { volumes: Array<{ name: string, driver: string, size: string, containerCount: number | null, containers: Array<string>, observedConsumers: Array<{ containerId: string, name: string }> }> } };

export type DeviceThresholdMachineAlertsQueryVariables = Exact<{
  device: string;
}>;


export type DeviceThresholdMachineAlertsQuery = { deviceThresholdAlerts: Array<{ id: string, revision: string, metric: DeviceThresholdMetric, thresholdBasisPoints: number, muteUntil: string | null, deliveryMuted: boolean, incident: { id: string, openedWindowEnd: string } | null, evidence: { state: DeviceThresholdEvidenceState, windowEnd: string | null, observedAt: string | null, expectedSlots: number, observedSlots: number, minuteMeansPercent: Array<number | null> } }> };

export type DeviceThresholdRequestReviewQueryVariables = Exact<{
  id: string;
}>;


export type DeviceThresholdRequestReviewQuery = { deviceThresholdReview: { metric: DeviceThresholdMetric | null, previousThresholdBasisPoints: number | null, proposedThresholdBasisPoints: number | null, previousMuteUntil: string | null, proposedMuteUntil: string | null, destinationIds: Array<string>, approvalIntent: string | null, request: { id: string, deviceId: string, ruleId: string | null, ruleRevision: string | null, revision: string, operation: DeviceThresholdOperation, state: DeviceThresholdRequestState, expiresAt: string } } };

export type DeviceThresholdApprovalForReviewMutationVariables = Exact<{
  id: string;
  revision: string;
  intent: string;
}>;


export type DeviceThresholdApprovalForReviewMutation = { approveDeviceThresholdChange: { id: string, deviceId: string, ruleId: string | null, ruleRevision: string | null, revision: string, operation: DeviceThresholdOperation, state: DeviceThresholdRequestState, expiresAt: string } };

export type LinkDevicesQueryVariables = Exact<{ [key: string]: never; }>;


export type LinkDevicesQuery = { linkDevices: Array<{ key: string, fingerprint: string, name: string, address: string, path: LinkPath, relay: string | null, expiresAt: string | null, streams: number }> };

export type LinkRelayQueryVariables = Exact<{ [key: string]: never; }>;


export type LinkRelayQuery = { linkRelay: { moveStartedAt: string | null, relay: { name: string, nodes: Array<string>, kind: LinkRelayKind }, next: { name: string, nodes: Array<string>, kind: LinkRelayKind } | null } };

export type CreateLinkInviteMutationVariables = Exact<{
  name: string;
}>;


export type CreateLinkInviteMutation = { createLinkInvite: { invite: string, expiresAt: string } };

export type RevokeLinkDeviceMutationVariables = Exact<{
  key: string;
}>;


export type RevokeLinkDeviceMutation = { revokeLinkDevice: number };

export type DeviceMetricsQueryVariables = Exact<{
  id: string;
  range: MetricRange;
}>;


export type DeviceMetricsQuery = { device: { id: string, metricsSource: MetricsSource, gpus: Array<{ index: number, name: string, vendor: GpuVendor, hasVram: boolean }>, batteries: Array<{ name: string, state: BatteryState }>, readings: { at: string, cpuPercent: number | null, memoryPercent: number | null, diskPercent: number | null, diskMount: string | null, otherDrives: number, vramPercent: number | null, vramGpu: { index: number, name: string, vendor: GpuVendor, hasVram: boolean } | null } | null, storage: { drives: Array<{ name: string | null, kind: DriveKind | null, sizeBytes: number | null, mounted: boolean, readBps: number | null, writeBps: number | null, busyPercent: number | null, mounts: Array<{ path: string, usedBytes: number | null, sizeBytes: number | null, percent: number | null }> }> }, metrics: Array<{ kind: MetricKind, label: string, gpuIndex: number | null, points: Array<{ at: string, value: number, min: number | null, max: number | null }> }> } | null };

export type MetricsAddedSubscriptionVariables = Exact<{
  deviceId: string;
}>;


export type MetricsAddedSubscription = { metricsAdded: { deviceId: string, at: string, samples: Array<{ kind: MetricKind, label: string, value: number }>, readings: { at: string, cpuPercent: number | null, memoryPercent: number | null, diskPercent: number | null, diskMount: string | null, otherDrives: number, vramPercent: number | null, vramGpu: { index: number, name: string, vendor: GpuVendor, hasVram: boolean } | null } } };

export type DaemonStatusQueryVariables = Exact<{
  id: string;
}>;


export type DaemonStatusQuery = { device: { id: string, metricsSource: MetricsSource, metricsStale: boolean, daemonVersion: string | null } | null };

export type EnrolDaemonMutationVariables = Exact<{
  deviceId: string;
}>;


export type EnrolDaemonMutation = { enrolDaemon: { code: string, expiresAt: string } };

export type RevokeDaemonTokenMutationVariables = Exact<{
  deviceId: string;
}>;


export type RevokeDaemonTokenMutation = { revokeDaemonToken: { id: string, metricsSource: MetricsSource, metricsStale: boolean, daemonVersion: string | null } };

export type SetDaemonNeedMutationVariables = Exact<{
  deviceId: string;
  need?: DaemonNeed | null | undefined;
}>;


export type SetDaemonNeedMutation = { setDaemonNeed: { id: string, daemonNeed: DaemonNeed | null } };

export type BatteryChargesAddedSubscriptionVariables = Exact<{ [key: string]: never; }>;


export type BatteryChargesAddedSubscription = { metricsAdded: { deviceId: string, samples: Array<{ kind: MetricKind, label: string, value: number }> } };

export type ContainerSamplesAddedSubscriptionVariables = Exact<{
  deviceId: string;
}>;


export type ContainerSamplesAddedSubscription = { metricsAdded: { deviceId: string, samples: Array<{ kind: MetricKind, label: string, value: number }> } };

export type CopyFieldsFragment = { id: string, address: string, origin: ModelCopyOrigin, format: ModelFormat, quantisation: string, repository: string, sizeBytes: number, fileCount: number, state: ModelCopyState, reason: string | null, createdAt: string, place: { kind: HostPlaceKind, id: string, name: string }, progress: { bytes: number, totalBytes: number, bytesPerSecond: number, secondsLeft: number | null } | null, load: { state: ModelLoadState, idleSeconds: number, pinned: boolean, readAt: string } | null };

export type HostingModelCopiesQueryVariables = Exact<{ [key: string]: never; }>;


export type HostingModelCopiesQuery = { modelCopies: Array<{ id: string, address: string, origin: ModelCopyOrigin, format: ModelFormat, quantisation: string, repository: string, sizeBytes: number, fileCount: number, state: ModelCopyState, reason: string | null, createdAt: string, place: { kind: HostPlaceKind, id: string, name: string }, progress: { bytes: number, totalBytes: number, bytesPerSecond: number, secondsLeft: number | null } | null, load: { state: ModelLoadState, idleSeconds: number, pinned: boolean, readAt: string } | null }> };

export type ModelPullChoicesQueryVariables = Exact<{ [key: string]: never; }>;


export type ModelPullChoicesQuery = { devicePolicies: Array<{ takesModelWork: boolean, stopReason: ModelWorkStop | null, device: { id: string, name: string } }>, libraryModels: Array<{ variants: Array<{ address: string, sizeBytes: number }> }> };

export type HostingPullModelMutationVariables = Exact<{
  deviceId: string;
  model: string;
}>;


export type HostingPullModelMutation = { pullModel: { id: string, address: string, origin: ModelCopyOrigin, format: ModelFormat, quantisation: string, repository: string, sizeBytes: number, fileCount: number, state: ModelCopyState, reason: string | null, createdAt: string, place: { kind: HostPlaceKind, id: string, name: string }, progress: { bytes: number, totalBytes: number, bytesPerSecond: number, secondsLeft: number | null } | null, load: { state: ModelLoadState, idleSeconds: number, pinned: boolean, readAt: string } | null } };

export type HostingRemoveModelCopyMutationVariables = Exact<{
  id: string;
}>;


export type HostingRemoveModelCopyMutation = { removeModelCopy: { id: string, address: string, origin: ModelCopyOrigin, format: ModelFormat, quantisation: string, repository: string, sizeBytes: number, fileCount: number, state: ModelCopyState, reason: string | null, createdAt: string, place: { kind: HostPlaceKind, id: string, name: string }, progress: { bytes: number, totalBytes: number, bytesPerSecond: number, secondsLeft: number | null } | null, load: { state: ModelLoadState, idleSeconds: number, pinned: boolean, readAt: string } | null } | null };

export type HostingModelKeepJobQueryVariables = Exact<{
  id: string;
}>;


export type HostingModelKeepJobQuery = { job: { job: { id: string, kind: string, type: string, deviceId: string | null, state: WorkJobState, reason: string | null, endedAt: string | null } } | null };

export type HostingKeepModelCopyMutationVariables = Exact<{
  id: string;
  keep: ModelKeepInput;
}>;


export type HostingKeepModelCopyMutation = { keepModelCopy: string };

export type HostingFoundModelsQueryVariables = Exact<{ [key: string]: never; }>;


export type HostingFoundModelsQuery = { foundModels: Array<{ found: string, tool: FoundModelTool, name: string, format: ModelFormat, fileCount: number, sizeBytes: number, usable: boolean, readAt: string, place: { kind: HostPlaceKind, id: string, name: string } }> };

export type HostingFindModelsMutationVariables = Exact<{
  deviceId: string;
}>;


export type HostingFindModelsMutation = { findModels: string };

export type HostingModelScanTargetsQueryVariables = Exact<{ [key: string]: never; }>;


export type HostingModelScanTargetsQuery = { devicePolicies: Array<{ stopReason: ModelWorkStop | null, device: { id: string, name: string } }> };

export type HostingModelScanQueryVariables = Exact<{
  id: string;
}>;


export type HostingModelScanQuery = { job: { job: { id: string, type: string, state: WorkJobState, endedAt: string | null } } | null };

export type HostingUseFoundModelMutationVariables = Exact<{
  deviceId: string;
  found: string;
}>;


export type HostingUseFoundModelMutation = { useFoundModel: { id: string, address: string, origin: ModelCopyOrigin, format: ModelFormat, quantisation: string, repository: string, sizeBytes: number, fileCount: number, state: ModelCopyState, reason: string | null, createdAt: string, place: { kind: HostPlaceKind, id: string, name: string }, progress: { bytes: number, totalBytes: number, bytesPerSecond: number, secondsLeft: number | null } | null, load: { state: ModelLoadState, idleSeconds: number, pinned: boolean, readAt: string } | null } };

export type HostingValidateModelCopyMutationVariables = Exact<{
  id: string;
}>;


export type HostingValidateModelCopyMutation = { validateModelCopy: { id: string, state: ModelCopyState, reason: string | null } };

export type HostingModelCombinationsQueryVariables = Exact<{ [key: string]: never; }>;


export type HostingModelCombinationsQuery = { modelCombinations: Array<{ copyId: string, deviceId: string, runtime: string | null, version: string | null, backend: string | null, state: ModelCopyState, validatedAt: string | null }> };

export type HostingModelHubSearchQueryVariables = Exact<{
  text: string;
  scope: ModelHubScope;
  sort: ModelHubSort;
  first: number;
}>;


export type HostingModelHubSearchQuery = { modelHubSearch: { readAt: string, organisationsLeftOut: number, repositories: Array<{ repository: string, organisation: string, approved: boolean, featured: boolean, formats: Array<ModelFormat>, downloads: number, likes: number, task: string | null, baseModel: string | null, licence: string | null, createdAt: string | null }> } };

export type HostingModelHubSettingsQueryVariables = Exact<{ [key: string]: never; }>;


export type HostingModelHubSettingsQuery = { featuredModelRepositories: Array<string>, modelHubCommunitySearch: boolean, libraryModels: Array<{ name: string, sourceRepositories: Array<string> }> };

export type HostingModelSourcePolicyQueryVariables = Exact<{ [key: string]: never; }>;


export type HostingModelSourcePolicyQuery = { approvedModelSources: Array<string>, modelPublisherApproval: ModelPublisherApproval };

export type HostingSetModelHubCommunityMutationVariables = Exact<{
  on: boolean;
}>;


export type HostingSetModelHubCommunityMutation = { setModelHubCommunitySearch: boolean };

export type HostingAddLibraryModelMutationVariables = Exact<{
  repository: string;
  confirmUntrusted: boolean;
  name?: string | null | undefined;
}>;


export type HostingAddLibraryModelMutation = { addLibraryModel: { name: string } };

export type HostingLibraryQueryVariables = Exact<{ [key: string]: never; }>;


export type HostingLibraryQuery = { libraryModels: Array<{ name: string, family: string | null, parameterCount: number | null, contextLength: number | null, capabilities: Array<ModelCapability>, licence: string | null, publisher: string | null, aliases: Array<string>, variants: Array<{ address: string, tag: string, format: ModelFormat, quantisation: string, sizeBytes: number }> }> };

export type HostingLibraryModelQueryVariables = Exact<{
  name: string;
}>;


export type HostingLibraryModelQuery = { libraryModel: { name: string, variants: Array<{ address: string, sourceRepository: string, revision: string, files: Array<{ path: string, sizeBytes: number, sha256: string }> }> } | null };

export type HostingModelFitsQueryVariables = Exact<{
  model: string;
  filter?: ModelFitFilter | null | undefined;
}>;


export type HostingModelFitsQuery = { modelFits: Array<{ variant: string, address: string, state: ModelFitState, placement: ModelPlacement | null, backend: string | null, contextTokens: number | null, largestContext: number | null, sizeBytes: number, neededBytes: number | null, usableBytes: number | null, reason: string, place: { kind: HostPlaceKind, id: string, name: string } }> };

export type HostingModelEndpointMachinesQueryVariables = Exact<{ [key: string]: never; }>;


export type HostingModelEndpointMachinesQuery = { devicePolicies: Array<{ device: { id: string, name: string } }> };

export type HostingModelEndpointQueryVariables = Exact<{
  device: string;
  target: string;
}>;


export type HostingModelEndpointQuery = { device: { id: string, name: string, os: OperatingSystem } | null, libraryModel: { name: string, aliases: Array<string>, variants: Array<{ tag: string, address: string }> } | null, modelAddressModels: Array<{ id: string, anima: { alias: string | null, variants: Array<{ tag: string, copies: Array<{ load: string | null, node: { id: string } }> }> } }> };

export type PhoneCodeAttentionQueryVariables = Exact<{ [key: string]: never; }>;


export type PhoneCodeAttentionQuery = { agentThreads: { nodes: Array<{ id: string }> } };

export type DeliveryFieldsFragment = { id: string, channelId: string | null, kind: NotificationKind, at: string, ok: boolean, reason: DeliveryReason | null, code: number | null };

export type NotificationChannelFieldsFragment = { id: string, name: string, kind: ChannelKind, onByDefault: boolean, settings:
    | { __typename: 'AppriseSettings', server: string, mode: AppriseMode, tags: Array<string> }
    | { __typename: 'EmailSettings', host: string, port: number, security: SmtpSecurity, username: string | null, from: string, to: Array<string>, passwordStored: boolean }
    | { __typename: 'NtfySettings', server: string, priority: number, tokenStored: boolean }
    | { __typename: 'WebhookSettings', origin: string, method: WebhookMethod, headerNames: Array<string> }
  , template: { title: string, body: string } | null, lastDelivery: { id: string, channelId: string | null, kind: NotificationKind, at: string, ok: boolean, reason: DeliveryReason | null, code: number | null } | null };

export type NotificationSettingsFieldsFragment = { certificateDays: Array<number>, placeholders: Array<string>, template: { title: string, body: string } };

export type NotificationChannelsQueryVariables = Exact<{ [key: string]: never; }>;


export type NotificationChannelsQuery = { notificationChannels: Array<{ id: string, name: string, kind: ChannelKind, onByDefault: boolean, settings:
      | { __typename: 'AppriseSettings', server: string, mode: AppriseMode, tags: Array<string> }
      | { __typename: 'EmailSettings', host: string, port: number, security: SmtpSecurity, username: string | null, from: string, to: Array<string>, passwordStored: boolean }
      | { __typename: 'NtfySettings', server: string, priority: number, tokenStored: boolean }
      | { __typename: 'WebhookSettings', origin: string, method: WebhookMethod, headerNames: Array<string> }
    , template: { title: string, body: string } | null, lastDelivery: { id: string, channelId: string | null, kind: NotificationKind, at: string, ok: boolean, reason: DeliveryReason | null, code: number | null } | null }> };

export type NotificationSettingsQueryVariables = Exact<{ [key: string]: never; }>;


export type NotificationSettingsQuery = { notificationSettings: { certificateDays: Array<number>, placeholders: Array<string>, template: { title: string, body: string } } };

export type CreateNotificationChannelMutationVariables = Exact<{
  input: NotificationChannelInput;
}>;


export type CreateNotificationChannelMutation = { createNotificationChannel: { id: string, name: string, kind: ChannelKind, onByDefault: boolean, settings:
      | { __typename: 'AppriseSettings', server: string, mode: AppriseMode, tags: Array<string> }
      | { __typename: 'EmailSettings', host: string, port: number, security: SmtpSecurity, username: string | null, from: string, to: Array<string>, passwordStored: boolean }
      | { __typename: 'NtfySettings', server: string, priority: number, tokenStored: boolean }
      | { __typename: 'WebhookSettings', origin: string, method: WebhookMethod, headerNames: Array<string> }
    , template: { title: string, body: string } | null, lastDelivery: { id: string, channelId: string | null, kind: NotificationKind, at: string, ok: boolean, reason: DeliveryReason | null, code: number | null } | null } };

export type UpdateNotificationChannelMutationVariables = Exact<{
  id: string;
  input: NotificationChannelInput;
}>;


export type UpdateNotificationChannelMutation = { updateNotificationChannel: { id: string, name: string, kind: ChannelKind, onByDefault: boolean, settings:
      | { __typename: 'AppriseSettings', server: string, mode: AppriseMode, tags: Array<string> }
      | { __typename: 'EmailSettings', host: string, port: number, security: SmtpSecurity, username: string | null, from: string, to: Array<string>, passwordStored: boolean }
      | { __typename: 'NtfySettings', server: string, priority: number, tokenStored: boolean }
      | { __typename: 'WebhookSettings', origin: string, method: WebhookMethod, headerNames: Array<string> }
    , template: { title: string, body: string } | null, lastDelivery: { id: string, channelId: string | null, kind: NotificationKind, at: string, ok: boolean, reason: DeliveryReason | null, code: number | null } | null } };

export type DeleteNotificationChannelMutationVariables = Exact<{
  id: string;
}>;


export type DeleteNotificationChannelMutation = { deleteNotificationChannel: string };

export type SendTestNotificationMutationVariables = Exact<{
  id: string;
}>;


export type SendTestNotificationMutation = { sendTestNotification: { id: string, channelId: string | null, kind: NotificationKind, at: string, ok: boolean, reason: DeliveryReason | null, code: number | null } };

export type SetNotificationSettingsMutationVariables = Exact<{
  input: NotificationSettingsInput;
}>;


export type SetNotificationSettingsMutation = { setNotificationSettings: { certificateDays: Array<number>, placeholders: Array<string>, template: { title: string, body: string } } };

export type DeviceOsUpdateStatusQueryVariables = Exact<{
  deviceId: string;
}>;


export type DeviceOsUpdateStatusQuery = { deviceOsUpdate: unknown };

export type DeviceOsUpdateRequestMutationVariables = Exact<{
  deviceId: string;
  action: OsUpdateAction;
  confirmed: boolean;
  reviewRevision?: string | null | undefined;
}>;


export type DeviceOsUpdateRequestMutation = { requestDeviceOsUpdate: boolean };

export type ResourceFieldsFragment = { id: string, kind: ResourceKind, state: ResourceState, foundAt: string, confirmedAt: string | null, evidence: Array<{ sign: RepositorySign, path: string | null }> };

export type ProjectFieldsFragment = { id: string, slug: string, name: string, subjectKey: string, syncedAt: string | null, repositories: Array<{ id: string, fullName: string, url: string, defaultBranch: string | null, private: boolean, archived: boolean, fork: boolean, description: string | null, leftOut: boolean, gone: boolean, primaryLanguage: string | null, stars: number | null, sizeKib: number | null, lastCommitAt: string | null, commitCount: number | null, createdAt: string | null }>, resources: Array<{ id: string, kind: ResourceKind, state: ResourceState, foundAt: string, confirmedAt: string | null, evidence: Array<{ sign: RepositorySign, path: string | null }> }> };

export type PreviewSizesFragment = { repositories: Array<{ id: string, preview: { mediaType: string, byteSize: number } | null }> };

export type ProjectsQueryVariables = Exact<{
  leftOut: boolean;
  first: number;
  after?: string | null | undefined;
  browse?: ProjectBrowse | null | undefined;
}>;


export type ProjectsQuery = { projects: { languages: Array<string>, edges: Array<{ node: { id: string, slug: string, name: string, subjectKey: string, syncedAt: string | null, repositories: Array<{ id: string, fullName: string, url: string, defaultBranch: string | null, private: boolean, archived: boolean, fork: boolean, description: string | null, leftOut: boolean, gone: boolean, primaryLanguage: string | null, stars: number | null, sizeKib: number | null, lastCommitAt: string | null, commitCount: number | null, createdAt: string | null, preview: { mediaType: string, byteSize: number } | null }>, resources: Array<{ id: string, kind: ResourceKind, state: ResourceState, foundAt: string, confirmedAt: string | null, evidence: Array<{ sign: RepositorySign, path: string | null }> }> } }>, pageInfo: { hasNextPage: boolean, endCursor: string | null } } };

export type ProjectsPlainQueryVariables = Exact<{
  leftOut: boolean;
  first: number;
  after?: string | null | undefined;
  browse?: ProjectBrowse | null | undefined;
}>;


export type ProjectsPlainQuery = { projects: { languages: Array<string>, edges: Array<{ node: { id: string, slug: string, name: string, subjectKey: string, syncedAt: string | null, repositories: Array<{ id: string, fullName: string, url: string, defaultBranch: string | null, private: boolean, archived: boolean, fork: boolean, description: string | null, leftOut: boolean, gone: boolean, primaryLanguage: string | null, stars: number | null, sizeKib: number | null, lastCommitAt: string | null, commitCount: number | null, createdAt: string | null }>, resources: Array<{ id: string, kind: ResourceKind, state: ResourceState, foundAt: string, confirmedAt: string | null, evidence: Array<{ sign: RepositorySign, path: string | null }> }> } }>, pageInfo: { hasNextPage: boolean, endCursor: string | null } } };

export type ProjectQueryVariables = Exact<{
  slug: string;
}>;


export type ProjectQuery = { project: { id: string, slug: string, name: string, subjectKey: string, syncedAt: string | null, repositories: Array<{ id: string, fullName: string, url: string, defaultBranch: string | null, private: boolean, archived: boolean, fork: boolean, description: string | null, leftOut: boolean, gone: boolean, primaryLanguage: string | null, stars: number | null, sizeKib: number | null, lastCommitAt: string | null, commitCount: number | null, createdAt: string | null, preview: { mediaType: string, byteSize: number } | null }>, resources: Array<{ id: string, kind: ResourceKind, state: ResourceState, foundAt: string, confirmedAt: string | null, evidence: Array<{ sign: RepositorySign, path: string | null }> }> } | null };

export type ProjectPlainQueryVariables = Exact<{
  slug: string;
}>;


export type ProjectPlainQuery = { project: { id: string, slug: string, name: string, subjectKey: string, syncedAt: string | null, repositories: Array<{ id: string, fullName: string, url: string, defaultBranch: string | null, private: boolean, archived: boolean, fork: boolean, description: string | null, leftOut: boolean, gone: boolean, primaryLanguage: string | null, stars: number | null, sizeKib: number | null, lastCommitAt: string | null, commitCount: number | null, createdAt: string | null }>, resources: Array<{ id: string, kind: ResourceKind, state: ResourceState, foundAt: string, confirmedAt: string | null, evidence: Array<{ sign: RepositorySign, path: string | null }> }> } | null };

export type ProjectPreviewQueryVariables = Exact<{
  slug: string;
}>;


export type ProjectPreviewQuery = { project: { id: string, repositories: Array<{ id: string, preview: { mediaType: string, data: string } | null }> } | null };

export type LeaveOutRepositoryMutationVariables = Exact<{
  id: string;
}>;


export type LeaveOutRepositoryMutation = { leaveOutRepository: { id: string, slug: string, name: string, subjectKey: string, syncedAt: string | null, repositories: Array<{ id: string, fullName: string, url: string, defaultBranch: string | null, private: boolean, archived: boolean, fork: boolean, description: string | null, leftOut: boolean, gone: boolean, primaryLanguage: string | null, stars: number | null, sizeKib: number | null, lastCommitAt: string | null, commitCount: number | null, createdAt: string | null, preview: { mediaType: string, byteSize: number } | null }>, resources: Array<{ id: string, kind: ResourceKind, state: ResourceState, foundAt: string, confirmedAt: string | null, evidence: Array<{ sign: RepositorySign, path: string | null }> }> } };

export type LeaveOutRepositoryPlainMutationVariables = Exact<{
  id: string;
}>;


export type LeaveOutRepositoryPlainMutation = { leaveOutRepository: { id: string, slug: string, name: string, subjectKey: string, syncedAt: string | null, repositories: Array<{ id: string, fullName: string, url: string, defaultBranch: string | null, private: boolean, archived: boolean, fork: boolean, description: string | null, leftOut: boolean, gone: boolean, primaryLanguage: string | null, stars: number | null, sizeKib: number | null, lastCommitAt: string | null, commitCount: number | null, createdAt: string | null }>, resources: Array<{ id: string, kind: ResourceKind, state: ResourceState, foundAt: string, confirmedAt: string | null, evidence: Array<{ sign: RepositorySign, path: string | null }> }> } };

export type RestoreRepositoryMutationVariables = Exact<{
  id: string;
}>;


export type RestoreRepositoryMutation = { restoreRepository: { id: string, slug: string, name: string, subjectKey: string, syncedAt: string | null, repositories: Array<{ id: string, fullName: string, url: string, defaultBranch: string | null, private: boolean, archived: boolean, fork: boolean, description: string | null, leftOut: boolean, gone: boolean, primaryLanguage: string | null, stars: number | null, sizeKib: number | null, lastCommitAt: string | null, commitCount: number | null, createdAt: string | null, preview: { mediaType: string, byteSize: number } | null }>, resources: Array<{ id: string, kind: ResourceKind, state: ResourceState, foundAt: string, confirmedAt: string | null, evidence: Array<{ sign: RepositorySign, path: string | null }> }> } };

export type RestoreRepositoryPlainMutationVariables = Exact<{
  id: string;
}>;


export type RestoreRepositoryPlainMutation = { restoreRepository: { id: string, slug: string, name: string, subjectKey: string, syncedAt: string | null, repositories: Array<{ id: string, fullName: string, url: string, defaultBranch: string | null, private: boolean, archived: boolean, fork: boolean, description: string | null, leftOut: boolean, gone: boolean, primaryLanguage: string | null, stars: number | null, sizeKib: number | null, lastCommitAt: string | null, commitCount: number | null, createdAt: string | null }>, resources: Array<{ id: string, kind: ResourceKind, state: ResourceState, foundAt: string, confirmedAt: string | null, evidence: Array<{ sign: RepositorySign, path: string | null }> }> } };

export type ConfirmProjectResourceMutationVariables = Exact<{
  id: string;
}>;


export type ConfirmProjectResourceMutation = { confirmProjectResource: { id: string, kind: ResourceKind, state: ResourceState, foundAt: string, confirmedAt: string | null, evidence: Array<{ sign: RepositorySign, path: string | null }> } };

export type QueueProjectSourceBuildMutationVariables = Exact<{
  input: SourceBuildInput;
}>;


export type QueueProjectSourceBuildMutation = { queueSourceBuild: { id: string, state: string, attempt: number, reason: string | null } };

export type ProjectSourceBuildStatusQueryVariables = Exact<{
  id: string;
}>;


export type ProjectSourceBuildStatusQuery = { sourceBuild: { id: string, state: string, attempt: number, reason: string | null } | null };

export type ProjectBuildPlacementQueryVariables = Exact<{
  project: string;
}>;


export type ProjectBuildPlacementQuery = { projectBuildPlacement: { pinned: { id: string, name: string, target: SourceBuildTarget | null, privateCheckout: boolean } | null, candidates: Array<{ id: string, name: string, target: SourceBuildTarget | null, privateCheckout: boolean }> } };

export type SetProjectBuildPinMutationVariables = Exact<{
  project: string;
  device?: string | null | undefined;
}>;


export type SetProjectBuildPinMutation = { setProjectBuildPin: { pinned: { id: string, name: string, target: SourceBuildTarget | null, privateCheckout: boolean } | null, candidates: Array<{ id: string, name: string, target: SourceBuildTarget | null, privateCheckout: boolean }> } };

export type QueueProjectDesktopBuildMutationVariables = Exact<{
  input: ProjectRecipeBuildInput;
}>;


export type QueueProjectDesktopBuildMutation = { queueProjectBuild: { id: string, state: WorkJobState, attempt: number, deviceId: string | null, placement: string | null, reason: string | null, createdAt: string, build: { recipe: string, commit: string, target: string, version: string | null } | null } };

export type ProjectBuildListQueryVariables = Exact<{
  project: string;
  first: number;
}>;


export type ProjectBuildListQuery = { jobs: { nodes: Array<{ id: string, type: string, state: WorkJobState, attempt: number, deviceId: string | null, placement: string | null, reason: string | null, createdAt: string, build: { recipe: string, commit: string, target: string, version: string | null } | null }> } };

export type ProjectBuildLogQueryVariables = Exact<{
  id: string;
}>;


export type ProjectBuildLogQuery = { job: { log: string, job: { id: string } } | null };

export type ForgeCodeDirectoryQueryVariables = Exact<{
  repository: string;
  ref?: string | null | undefined;
  path?: string | null | undefined;
  fresh?: boolean | null | undefined;
}>;


export type ForgeCodeDirectoryQuery = { codeDirectory: { ref: string, path: string, partial: boolean, entries: Array<{ name: string, path: string, kind: CodeEntryKind, size: number }>, read: { at: string, stale: boolean, problem: string | null } } };

export type ForgeCodeFileQueryVariables = Exact<{
  repository: string;
  ref?: string | null | undefined;
  path: string;
}>;


export type ForgeCodeFileQuery = { codeFile: { path: string, name: string, size: number, content: CodeFileContent, text: string | null, url: string } };

export type ForgeReadFieldsFragment = { at: string, stale: boolean, problem: string | null };

export type ForgePageFieldsFragment = { hasNextPage: boolean, endCursor: string | null };

export type CommitChecksFieldsFragment = { state: ChecksState, passed: number, failed: number, pending: number, failing: Array<string> };

export type ProjectAccessQueryVariables = Exact<{
  slug: string;
}>;


export type ProjectAccessQuery = { project: { repositories: Array<{ id: string, access: RepositoryAccess }> } | null };

export type SharedProjectGroupsQueryVariables = Exact<{ [key: string]: never; }>;


export type SharedProjectGroupsQuery = { projectGroups: Array<{ id: string, name: string, projectIds: Array<string> }> };

export type CreateSharedProjectGroupMutationVariables = Exact<{
  name: string;
  projects: Array<string> | string;
}>;


export type CreateSharedProjectGroupMutation = { createProjectGroup: { id: string } };

export type RenameSharedProjectGroupMutationVariables = Exact<{
  id: string;
  name: string;
}>;


export type RenameSharedProjectGroupMutation = { renameProjectGroup: { id: string } };

export type MoveSharedProjectsMutationVariables = Exact<{
  projects: Array<string> | string;
  group?: string | null | undefined;
}>;


export type MoveSharedProjectsMutation = { setProjectsGroup: Array<string> };

export type DeleteSharedProjectGroupMutationVariables = Exact<{
  id: string;
}>;


export type DeleteSharedProjectGroupMutation = { deleteProjectGroup: string };

export type ImportDeviceProjectGroupMutationVariables = Exact<{
  input: ProjectGroupImportInput;
}>;


export type ImportDeviceProjectGroupMutation = { importProjectGroup: Array<string> };

export type CommitFieldsFragment = { sha: string, title: string, authorName: string, authorLogin: string | null, committedAt: string, url: string, checks: { state: ChecksState, passed: number, failed: number, pending: number, failing: Array<string> } | null };

export type ForgeCommitsQueryVariables = Exact<{
  repository: string;
  ref?: string | null | undefined;
  after?: string | null | undefined;
  fresh?: boolean | null | undefined;
}>;


export type ForgeCommitsQuery = { commits: { edges: Array<{ node: { sha: string, title: string, authorName: string, authorLogin: string | null, committedAt: string, url: string, checks: { state: ChecksState, passed: number, failed: number, pending: number, failing: Array<string> } | null } }>, pageInfo: { hasNextPage: boolean, endCursor: string | null }, read: { at: string, stale: boolean, problem: string | null } } };

export type ForgeBranchesQueryVariables = Exact<{
  repository: string;
  after?: string | null | undefined;
  fresh?: boolean | null | undefined;
}>;


export type ForgeBranchesQuery = { branches: { edges: Array<{ node: { name: string, sha: string, protected: boolean, default: boolean } }>, pageInfo: { hasNextPage: boolean, endCursor: string | null }, read: { at: string, stale: boolean, problem: string | null } } };

export type ForgeReleasesQueryVariables = Exact<{
  repository: string;
  after?: string | null | undefined;
  fresh?: boolean | null | undefined;
}>;


export type ForgeReleasesQuery = { repositoryReleases: { edges: Array<{ node: { id: string, tag: string, name: string | null, draft: boolean, prerelease: boolean, publishedAt: string | null, createdAt: string, url: string } }>, pageInfo: { hasNextPage: boolean, endCursor: string | null }, read: { at: string, stale: boolean, problem: string | null } } };

export type PullRequestFieldsFragment = { repository: string, number: number, title: string, state: PullRequestState, draft: boolean, authorLogin: string, headBranch: string, headSha: string, baseBranch: string, fromFork: boolean, headRepository: string | null, labels: Array<string>, updatedAt: string, url: string, mergeability: { state: MergeState, canMerge: boolean } | null, checks: { state: ChecksState, passed: number, failed: number, pending: number, failing: Array<string> } | null };

export type IssueFieldsFragment = { repository: string, number: number, title: string, open: boolean, closeReason: IssueCloseReason | null, authorLogin: string, labels: Array<string>, assignees: Array<string>, comments: number, updatedAt: string, url: string, body: string | null, bodyCut: boolean };

export type IssueCommentFieldsFragment = { id: string, authorLogin: string, body: string, bodyCut: boolean, createdAt: string, url: string };

export type WorkflowRunFieldsFragment = { repository: string, id: string, name: string, runNumber: number, event: string, status: WorkflowRunStatus, conclusion: WorkflowConclusion | null, branch: string | null, headSha: string, commitTitle: string | null, actorLogin: string | null, fromFork: boolean, createdAt: string, url: string, rerunnable: boolean, failedJobsRerunnable: boolean, cancellable: boolean };

export type ForgePullRequestsQueryVariables = Exact<{
  repository: string;
  state?: OpenOrClosed | null | undefined;
  after?: string | null | undefined;
  fresh?: boolean | null | undefined;
}>;


export type ForgePullRequestsQuery = { pullRequests: { mergeMethods: Array<MergeMethod>, edges: Array<{ node: { repository: string, number: number, title: string, state: PullRequestState, draft: boolean, authorLogin: string, headBranch: string, headSha: string, baseBranch: string, fromFork: boolean, headRepository: string | null, labels: Array<string>, updatedAt: string, url: string, mergeability: { state: MergeState, canMerge: boolean } | null, checks: { state: ChecksState, passed: number, failed: number, pending: number, failing: Array<string> } | null } }>, pageInfo: { hasNextPage: boolean, endCursor: string | null }, read: { at: string, stale: boolean, problem: string | null } } };

export type ForgeIssuesQueryVariables = Exact<{
  repository: string;
  state?: OpenOrClosed | null | undefined;
  after?: string | null | undefined;
  fresh?: boolean | null | undefined;
}>;


export type ForgeIssuesQuery = { issues: { edges: Array<{ node: { repository: string, number: number, title: string, open: boolean, closeReason: IssueCloseReason | null, authorLogin: string, labels: Array<string>, assignees: Array<string>, comments: number, updatedAt: string, url: string, body: string | null, bodyCut: boolean } }>, pageInfo: { hasNextPage: boolean, endCursor: string | null }, read: { at: string, stale: boolean, problem: string | null } } };

export type ForgeIssueCommentsQueryVariables = Exact<{
  repository: string;
  number: number;
  after?: string | null | undefined;
  fresh?: boolean | null | undefined;
}>;


export type ForgeIssueCommentsQuery = { issueComments: { edges: Array<{ node: { id: string, authorLogin: string, body: string, bodyCut: boolean, createdAt: string, url: string } }>, pageInfo: { hasNextPage: boolean, endCursor: string | null }, read: { at: string, stale: boolean, problem: string | null } } };

export type ForgeWorkflowsQueryVariables = Exact<{
  repository: string;
  fresh?: boolean | null | undefined;
}>;


export type ForgeWorkflowsQuery = { workflows: Array<{ id: string, name: string, path: string, active: boolean }> };

export type ForgeWorkflowRunsQueryVariables = Exact<{
  repository: string;
  after?: string | null | undefined;
  fresh?: boolean | null | undefined;
}>;


export type ForgeWorkflowRunsQuery = { workflowRuns: { edges: Array<{ node: { repository: string, id: string, name: string, runNumber: number, event: string, status: WorkflowRunStatus, conclusion: WorkflowConclusion | null, branch: string | null, headSha: string, commitTitle: string | null, actorLogin: string | null, fromFork: boolean, createdAt: string, url: string, rerunnable: boolean, failedJobsRerunnable: boolean, cancellable: boolean } }>, pageInfo: { hasNextPage: boolean, endCursor: string | null }, read: { at: string, stale: boolean, problem: string | null } } };

export type ForgeCreateIssueMutationVariables = Exact<{
  input: NewIssueInput;
}>;


export type ForgeCreateIssueMutation = { createIssue: { repository: string, number: number, title: string, open: boolean, closeReason: IssueCloseReason | null, authorLogin: string, labels: Array<string>, assignees: Array<string>, comments: number, updatedAt: string, url: string, body: string | null, bodyCut: boolean } };

export type ForgeAddIssueCommentMutationVariables = Exact<{
  repository: string;
  number: number;
  body: string;
}>;


export type ForgeAddIssueCommentMutation = { addIssueComment: { id: string, authorLogin: string, body: string, bodyCut: boolean, createdAt: string, url: string } };

export type ForgeSetIssueOpenMutationVariables = Exact<{
  repository: string;
  number: number;
  open: boolean;
  reason?: IssueCloseReason | null | undefined;
}>;


export type ForgeSetIssueOpenMutation = { setIssueOpen: { repository: string, number: number, title: string, open: boolean, closeReason: IssueCloseReason | null, authorLogin: string, labels: Array<string>, assignees: Array<string>, comments: number, updatedAt: string, url: string, body: string | null, bodyCut: boolean } };

export type ForgeMergePullRequestMutationVariables = Exact<{
  input: MergePullRequestInput;
}>;


export type ForgeMergePullRequestMutation = { mergePullRequest: { repository: string, number: number, title: string, state: PullRequestState, draft: boolean, authorLogin: string, headBranch: string, headSha: string, baseBranch: string, fromFork: boolean, headRepository: string | null, labels: Array<string>, updatedAt: string, url: string, mergeability: { state: MergeState, canMerge: boolean } | null, checks: { state: ChecksState, passed: number, failed: number, pending: number, failing: Array<string> } | null } };

export type ForgeMergePullRequestsMutationVariables = Exact<{
  pullRequests: Array<PullRequestTargetInput> | PullRequestTargetInput;
  method: MergeMethod;
}>;


export type ForgeMergePullRequestsMutation = { mergePullRequests: Array<{ number: number, outcome: MergeOutcome, message: string }> };

export type ForgeRerunWorkflowRunMutationVariables = Exact<{
  repository: string;
  runId: string;
  expectedHeadSha: string;
}>;


export type ForgeRerunWorkflowRunMutation = { rerunWorkflowRun: { repository: string, id: string, name: string, runNumber: number, event: string, status: WorkflowRunStatus, conclusion: WorkflowConclusion | null, branch: string | null, headSha: string, commitTitle: string | null, actorLogin: string | null, fromFork: boolean, createdAt: string, url: string, rerunnable: boolean, failedJobsRerunnable: boolean, cancellable: boolean } };

export type ForgeRerunFailedWorkflowJobsMutationVariables = Exact<{
  repository: string;
  runId: string;
  expectedHeadSha: string;
}>;


export type ForgeRerunFailedWorkflowJobsMutation = { rerunFailedWorkflowJobs: { repository: string, id: string, name: string, runNumber: number, event: string, status: WorkflowRunStatus, conclusion: WorkflowConclusion | null, branch: string | null, headSha: string, commitTitle: string | null, actorLogin: string | null, fromFork: boolean, createdAt: string, url: string, rerunnable: boolean, failedJobsRerunnable: boolean, cancellable: boolean } };

export type ForgeCancelWorkflowRunMutationVariables = Exact<{
  repository: string;
  runId: string;
  expectedHeadSha: string;
}>;


export type ForgeCancelWorkflowRunMutation = { cancelWorkflowRun: { repository: string, id: string, name: string, runNumber: number, event: string, status: WorkflowRunStatus, conclusion: WorkflowConclusion | null, branch: string | null, headSha: string, commitTitle: string | null, actorLogin: string | null, fromFork: boolean, createdAt: string, url: string, rerunnable: boolean, failedJobsRerunnable: boolean, cancellable: boolean } };

export type ForgeDispatchWorkflowMutationVariables = Exact<{
  input: DispatchWorkflowInput;
}>;


export type ForgeDispatchWorkflowMutation = { dispatchWorkflow: { workflowId: string, branch: string, acceptedAt: string } };

export type RetentionQueryVariables = Exact<{ [key: string]: never; }>;


export type RetentionQuery = { retention: Array<{ subject: RetentionSubject, days: number, minDays: number, maxDays: number, defaultDays: number }> };

export type SetRetentionMutationVariables = Exact<{
  subject: RetentionSubject;
  days: number;
}>;


export type SetRetentionMutation = { setRetention: { subject: RetentionSubject, days: number, minDays: number, maxDays: number, defaultDays: number } };

export type StartSessionMutationVariables = Exact<{
  input: StartSessionInput;
}>;


export type StartSessionMutation = { startSession: { sessionId: string, token: string, tunnelPath: string, expiresAt: string, wakeSent: boolean } };

export type EndSessionMutationVariables = Exact<{
  id: string;
}>;


export type EndSessionMutation = { endSession: { id: string, deviceId: string | null, deviceName: string, protocol: Protocol, startedAt: string, endedAt: string | null, endReason: SessionEndReason | null } };

export type TestConnectionMutationVariables = Exact<{
  input: ConnectionTestInput;
}>;


export type TestConnectionMutation = { testConnection: { reachable: boolean, authenticated: boolean, hostKeyChanged: boolean, message: string | null, hostKey: { algorithm: string, fingerprintSha256: string, firstSeenAt: string } | null } };

export type AcceptHostKeyMutationVariables = Exact<{
  deviceId: string;
  fingerprintSha256: string;
}>;


export type AcceptHostKeyMutation = { acceptHostKey: { algorithm: string, fingerprintSha256: string, firstSeenAt: string } };

export type TestRemoteConnectionMutationVariables = Exact<{
  input: ConnectionTestInput;
}>;


export type TestRemoteConnectionMutation = { testConnection: { reachable: boolean, authenticated: boolean, hostKeyChanged: boolean, message: string | null, certificateChanged: boolean, certificateMatched: boolean, hostKey: { algorithm: string, fingerprintSha256: string, firstSeenAt: string } | null, serverCertificate: { fingerprintSha256: string, subject: string | null, notAfter: string | null, firstSeenAt: string } | null } };

export type AcceptServerCertificateMutationVariables = Exact<{
  deviceId: string;
  fingerprintSha256: string;
}>;


export type AcceptServerCertificateMutation = { acceptServerCertificate: { fingerprintSha256: string, subject: string | null, notAfter: string | null, firstSeenAt: string } };

export type AcceptVncServerCertificateMutationVariables = Exact<{
  deviceId: string;
  fingerprintSha256: string;
}>;


export type AcceptVncServerCertificateMutation = { acceptVncServerCertificate: { fingerprintSha256: string, subject: string | null, notAfter: string | null, firstSeenAt: string } };

export type DeviceTransferQueryVariables = Exact<{
  id: string;
}>;


export type DeviceTransferQuery = { device: { transfer: { copy: boolean, paste: boolean } } | null };

export type SetRdpCredentialMutationVariables = Exact<{
  deviceId: string;
  credential: PasswordCredentialInput;
}>;


export type SetRdpCredentialMutation = { setRdpCredential: { credentialStored: boolean } };

export type SetVncCredentialMutationVariables = Exact<{
  deviceId: string;
  credential: PasswordCredentialInput;
}>;


export type SetVncCredentialMutation = { setVncCredential: { credentialStored: boolean } };

export type DeviceSessionsQueryVariables = Exact<{
  deviceId: string;
  first?: number | null | undefined;
  after?: string | null | undefined;
}>;


export type DeviceSessionsQuery = { sessions: { pageInfo: { hasNextPage: boolean, endCursor: string | null }, edges: Array<{ node: { id: string, protocol: Protocol, operatorName: string, startedAt: string, endedAt: string | null, endReason: SessionEndReason | null } }> } };

export type OpenFilesMutationVariables = Exact<{
  sessionId: string;
}>;


export type OpenFilesMutation = { openFiles: { sessionId: string, token: string, tunnelPath: string, expiresAt: string } };

export type LiveSessionsQueryVariables = Exact<{
  first?: number | null | undefined;
}>;


export type LiveSessionsQuery = { sessions: { edges: Array<{ node: { id: string, deviceId: string | null, deviceName: string, protocol: Protocol, operatorName: string, startedAt: string, clientAddr: string } }> } };

export type LiveSessionChangedSubscriptionVariables = Exact<{ [key: string]: never; }>;


export type LiveSessionChangedSubscription = { sessionChanged: { session: { id: string, deviceId: string | null, deviceName: string, protocol: Protocol, operatorName: string, startedAt: string, clientAddr: string, endedAt: string | null, endReason: SessionEndReason | null } } };

export type WakeDeviceMutationVariables = Exact<{
  deviceId: string;
}>;


export type WakeDeviceMutation = { wakeDevice: { sentAt: string, relayName: string } };

export type SourcesQueryVariables = Exact<{ [key: string]: never; }>;


export type SourcesQuery = { sources: Array<{ key: string, name: string, accounts: Array<{ id: string, sourceKey: string, label: string, instanceKey: string, health: SourceHealth, pausedBy: PauseReason | null, lastSyncAt: string | null, lastError: string | null, syncing: boolean, runs: Array<{ id: string, trigger: SyncTrigger, startedAt: string, endedAt: string | null, outcome: SyncOutcome | null, inserted: number, changed: number, unchanged: number, removed: number, error: string | null }> }> }> };

export type ConnectGithubAppMutationVariables = Exact<{
  input: GithubAppInput;
}>;


export type ConnectGithubAppMutation = { connectGithubApp: { id: string, sourceKey: string, label: string, instanceKey: string, health: SourceHealth, pausedBy: PauseReason | null, lastSyncAt: string | null, lastError: string | null, syncing: boolean, runs: Array<{ id: string, trigger: SyncTrigger, startedAt: string, endedAt: string | null, outcome: SyncOutcome | null, inserted: number, changed: number, unchanged: number, removed: number, error: string | null }> } };

export type SyncSourceAccountMutationVariables = Exact<{
  id: string;
}>;


export type SyncSourceAccountMutation = { syncSourceAccount: { id: string, sourceKey: string, label: string, instanceKey: string, health: SourceHealth, pausedBy: PauseReason | null, lastSyncAt: string | null, lastError: string | null, syncing: boolean, runs: Array<{ id: string, trigger: SyncTrigger, startedAt: string, endedAt: string | null, outcome: SyncOutcome | null, inserted: number, changed: number, unchanged: number, removed: number, error: string | null }> } };

export type SetSourceAccountPausedMutationVariables = Exact<{
  id: string;
  paused: boolean;
}>;


export type SetSourceAccountPausedMutation = { setSourceAccountPaused: { id: string, sourceKey: string, label: string, instanceKey: string, health: SourceHealth, pausedBy: PauseReason | null, lastSyncAt: string | null, lastError: string | null, syncing: boolean, runs: Array<{ id: string, trigger: SyncTrigger, startedAt: string, endedAt: string | null, outcome: SyncOutcome | null, inserted: number, changed: number, unchanged: number, removed: number, error: string | null }> } };

export type RemoveSourceAccountMutationVariables = Exact<{
  id: string;
  deleteRecords: boolean;
}>;


export type RemoveSourceAccountMutation = { removeSourceAccount: string };

export type SourceAccountChangedSubscriptionVariables = Exact<{ [key: string]: never; }>;


export type SourceAccountChangedSubscription = { sourceAccountChanged: { id: string, sourceKey: string, label: string, instanceKey: string, health: SourceHealth, pausedBy: PauseReason | null, lastSyncAt: string | null, lastError: string | null, syncing: boolean, runs: Array<{ id: string, trigger: SyncTrigger, startedAt: string, endedAt: string | null, outcome: SyncOutcome | null, inserted: number, changed: number, unchanged: number, removed: number, error: string | null }> } };

export type GithubBrowserFlowQueryVariables = Exact<{ [key: string]: never; }>;


export type GithubBrowserFlowQuery = { sources: Array<{ key: string, connectPageUrl: string | null }> };

export type GithubConnectQueryVariables = Exact<{ [key: string]: never; }>;


export type GithubConnectQuery = { githubConnect: { id: string, phase: GithubConnectPhase, startedBy: ActorKind, expiresAt: string, pageUrl: string, appSlug: string | null, ownerLogin: string | null, installUrl: string | null, appSettingsUrl: string | null, failure: GithubConnectFailure | null, message: string | null, account: { health: SourceHealth, pausedBy: PauseReason | null } | null } | null };

export type StartGithubConnectMutationVariables = Exact<{
  input?: StartGithubConnectInput | null | undefined;
}>;


export type StartGithubConnectMutation = { startGithubConnect: { id: string, phase: GithubConnectPhase, startedBy: ActorKind, expiresAt: string, pageUrl: string, appSlug: string | null, ownerLogin: string | null, installUrl: string | null, appSettingsUrl: string | null, failure: GithubConnectFailure | null, message: string | null, account: { health: SourceHealth, pausedBy: PauseReason | null } | null } };

export type OpenGithubConnectMutationVariables = Exact<{
  id: string;
}>;


export type OpenGithubConnectMutation = { openGithubConnect: { url: string } };

export type CancelGithubConnectMutationVariables = Exact<{
  id: string;
}>;


export type CancelGithubConnectMutation = { cancelGithubConnect: { id: string, phase: GithubConnectPhase, startedBy: ActorKind, expiresAt: string, pageUrl: string, appSlug: string | null, ownerLogin: string | null, installUrl: string | null, appSettingsUrl: string | null, failure: GithubConnectFailure | null, message: string | null, account: { health: SourceHealth, pausedBy: PauseReason | null } | null } };

export type GithubConnectChangedSubscriptionVariables = Exact<{ [key: string]: never; }>;


export type GithubConnectChangedSubscription = { githubConnectChanged: { id: string, phase: GithubConnectPhase, startedBy: ActorKind, expiresAt: string, pageUrl: string, appSlug: string | null, ownerLogin: string | null, installUrl: string | null, appSettingsUrl: string | null, failure: GithubConnectFailure | null, message: string | null, account: { health: SourceHealth, pausedBy: PauseReason | null } | null } };

export type VpnNodeFieldsFragment = { name: string, address: string, os: string, role: VpnRole, tags: Array<string>, routes: Array<string>, waitingRoutes: Array<string>, online: boolean, lastSeen: string | null, keyExpiry: string | null, keyState: KeyState, path: VpnPath, relayRegion: string | null, inAnima: boolean, device: { id: string, name: string } | null };

export type VpnPictureFieldsFragment = { readAt: string, fresh: boolean, broker: BrokerState, hub: { name: string, address: string, os: string, role: VpnRole, tags: Array<string>, routes: Array<string>, waitingRoutes: Array<string>, online: boolean, lastSeen: string | null, keyExpiry: string | null, keyState: KeyState, path: VpnPath, relayRegion: string | null, inAnima: boolean, device: { id: string, name: string } | null }, sites: Array<{ state: SiteRouteState, path: VpnPath, relayRegion: string | null, hasPingCheck: boolean, site: { id: string, name: string, subnet: string }, router: { name: string, address: string, os: string, role: VpnRole, tags: Array<string>, routes: Array<string>, waitingRoutes: Array<string>, online: boolean, lastSeen: string | null, keyExpiry: string | null, keyState: KeyState, path: VpnPath, relayRegion: string | null, inAnima: boolean, device: { id: string, name: string } | null } | null, waitingRouter: { name: string, address: string, os: string, role: VpnRole, tags: Array<string>, routes: Array<string>, waitingRoutes: Array<string>, online: boolean, lastSeen: string | null, keyExpiry: string | null, keyState: KeyState, path: VpnPath, relayRegion: string | null, inAnima: boolean, device: { id: string, name: string } | null } | null }>, nodes: Array<{ name: string, address: string, os: string, role: VpnRole, tags: Array<string>, routes: Array<string>, waitingRoutes: Array<string>, online: boolean, lastSeen: string | null, keyExpiry: string | null, keyState: KeyState, path: VpnPath, relayRegion: string | null, inAnima: boolean, device: { id: string, name: string } | null }> };

export type VpnQueryVariables = Exact<{ [key: string]: never; }>;


export type VpnQuery = { vpn: { readAt: string, fresh: boolean, broker: BrokerState, hub: { name: string, address: string, os: string, role: VpnRole, tags: Array<string>, routes: Array<string>, waitingRoutes: Array<string>, online: boolean, lastSeen: string | null, keyExpiry: string | null, keyState: KeyState, path: VpnPath, relayRegion: string | null, inAnima: boolean, device: { id: string, name: string } | null }, sites: Array<{ state: SiteRouteState, path: VpnPath, relayRegion: string | null, hasPingCheck: boolean, site: { id: string, name: string, subnet: string }, router: { name: string, address: string, os: string, role: VpnRole, tags: Array<string>, routes: Array<string>, waitingRoutes: Array<string>, online: boolean, lastSeen: string | null, keyExpiry: string | null, keyState: KeyState, path: VpnPath, relayRegion: string | null, inAnima: boolean, device: { id: string, name: string } | null } | null, waitingRouter: { name: string, address: string, os: string, role: VpnRole, tags: Array<string>, routes: Array<string>, waitingRoutes: Array<string>, online: boolean, lastSeen: string | null, keyExpiry: string | null, keyState: KeyState, path: VpnPath, relayRegion: string | null, inAnima: boolean, device: { id: string, name: string } | null } | null }>, nodes: Array<{ name: string, address: string, os: string, role: VpnRole, tags: Array<string>, routes: Array<string>, waitingRoutes: Array<string>, online: boolean, lastSeen: string | null, keyExpiry: string | null, keyState: KeyState, path: VpnPath, relayRegion: string | null, inAnima: boolean, device: { id: string, name: string } | null }> } | null };

export type VpnLoginServerQueryVariables = Exact<{ [key: string]: never; }>;


export type VpnLoginServerQuery = { vpnLoginServer: string };

export type VpnChangedSubscriptionVariables = Exact<{ [key: string]: never; }>;


export type VpnChangedSubscription = { vpnChanged: { readAt: string, fresh: boolean, broker: BrokerState, hub: { name: string, address: string, os: string, role: VpnRole, tags: Array<string>, routes: Array<string>, waitingRoutes: Array<string>, online: boolean, lastSeen: string | null, keyExpiry: string | null, keyState: KeyState, path: VpnPath, relayRegion: string | null, inAnima: boolean, device: { id: string, name: string } | null }, sites: Array<{ state: SiteRouteState, path: VpnPath, relayRegion: string | null, hasPingCheck: boolean, site: { id: string, name: string, subnet: string }, router: { name: string, address: string, os: string, role: VpnRole, tags: Array<string>, routes: Array<string>, waitingRoutes: Array<string>, online: boolean, lastSeen: string | null, keyExpiry: string | null, keyState: KeyState, path: VpnPath, relayRegion: string | null, inAnima: boolean, device: { id: string, name: string } | null } | null, waitingRouter: { name: string, address: string, os: string, role: VpnRole, tags: Array<string>, routes: Array<string>, waitingRoutes: Array<string>, online: boolean, lastSeen: string | null, keyExpiry: string | null, keyState: KeyState, path: VpnPath, relayRegion: string | null, inAnima: boolean, device: { id: string, name: string } | null } | null }>, nodes: Array<{ name: string, address: string, os: string, role: VpnRole, tags: Array<string>, routes: Array<string>, waitingRoutes: Array<string>, online: boolean, lastSeen: string | null, keyExpiry: string | null, keyState: KeyState, path: VpnPath, relayRegion: string | null, inAnima: boolean, device: { id: string, name: string } | null }> } };

export type CreateVpnInviteMutationVariables = Exact<{ [key: string]: never; }>;


export type CreateVpnInviteMutation = { createVpnInvite: { key: string, expiresAt: string, steps: Array<string> } };

export type CreateRouterKeyMutationVariables = Exact<{
  siteId: string;
}>;


export type CreateRouterKeyMutation = { createRouterKey: { key: string, expiresAt: string, steps: Array<string> } };

export type RegisterVpnNodeMutationVariables = Exact<{
  authId: string;
}>;


export type RegisterVpnNodeMutation = { registerVpnNode: { name: string, address: string, keyExpiry: string | null } };

export type RenewVpnKeyMutationVariables = Exact<{
  name: string;
}>;


export type RenewVpnKeyMutation = { renewVpnKey: { name: string, address: string, keyExpiry: string | null } };

export type ApproveSiteRouteMutationVariables = Exact<{
  siteId: string;
}>;


export type ApproveSiteRouteMutation = { approveSiteRoute: boolean };

export type WebInterfaceSuggestionFieldsFragment = { checkId: string, url: string, label: string };

export type WebInterfaceFieldsFragment = { id: string, deviceId: string, label: string, url: string, openIn: OpenIn, pinnedFingerprintSha256: string | null, pinnedAt: string | null };

export type CreateWebInterfaceMutationVariables = Exact<{
  deviceId: string;
  input: WebInterfaceInput;
}>;


export type CreateWebInterfaceMutation = { createWebInterface: { id: string, deviceId: string, label: string, url: string, openIn: OpenIn, pinnedFingerprintSha256: string | null, pinnedAt: string | null } };

export type UpdateWebInterfaceMutationVariables = Exact<{
  id: string;
  input: WebInterfaceInput;
}>;


export type UpdateWebInterfaceMutation = { updateWebInterface: { id: string, deviceId: string, label: string, url: string, openIn: OpenIn, pinnedFingerprintSha256: string | null, pinnedAt: string | null } };

export type DeleteWebInterfaceMutationVariables = Exact<{
  id: string;
}>;


export type DeleteWebInterfaceMutation = { deleteWebInterface: string };

export type AcceptWebInterfaceSuggestionMutationVariables = Exact<{
  checkId: string;
}>;


export type AcceptWebInterfaceSuggestionMutation = { acceptWebInterfaceSuggestion: { id: string, deviceId: string, label: string, url: string, openIn: OpenIn, pinnedFingerprintSha256: string | null, pinnedAt: string | null } };

export type DismissWebInterfaceSuggestionMutationVariables = Exact<{
  checkId: string;
}>;


export type DismissWebInterfaceSuggestionMutation = { dismissWebInterfaceSuggestion: string };

export type AcceptWebCertificateMutationVariables = Exact<{
  id: string;
  fingerprintSha256: string;
}>;


export type AcceptWebCertificateMutation = { acceptWebCertificate: { id: string, pinnedFingerprintSha256: string | null, pinnedAt: string | null } };

export type RunningJobFragment = { id: string, type: string, kind: string, projectId: string | null, repository: string | null, state: WorkJobState, deviceId: string | null, createdAt: string, claimedAt: string | null, placement: string | null };

export type RunningWorkQueryVariables = Exact<{
  first?: number | null | undefined;
}>;


export type RunningWorkQuery = { queued: { nodes: Array<{ id: string, type: string, kind: string, projectId: string | null, repository: string | null, state: WorkJobState, deviceId: string | null, createdAt: string, claimedAt: string | null, placement: string | null }> }, claimed: { nodes: Array<{ id: string, type: string, kind: string, projectId: string | null, repository: string | null, state: WorkJobState, deviceId: string | null, createdAt: string, claimedAt: string | null, placement: string | null }> }, preparing: { nodes: Array<{ id: string, type: string, kind: string, projectId: string | null, repository: string | null, state: WorkJobState, deviceId: string | null, createdAt: string, claimedAt: string | null, placement: string | null }> }, running: { nodes: Array<{ id: string, type: string, kind: string, projectId: string | null, repository: string | null, state: WorkJobState, deviceId: string | null, createdAt: string, claimedAt: string | null, placement: string | null }> }, finishing: { nodes: Array<{ id: string, type: string, kind: string, projectId: string | null, repository: string | null, state: WorkJobState, deviceId: string | null, createdAt: string, claimedAt: string | null, placement: string | null }> } };

export const AgentUsageSumsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"AgentUsageSums"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentUsageRow"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sessions"}},{"kind":"Field","name":{"kind":"Name","value":"prompts"}},{"kind":"Field","name":{"kind":"Name","value":"toolCalls"}},{"kind":"Field","name":{"kind":"Name","value":"inputTokens"}},{"kind":"Field","name":{"kind":"Name","value":"outputTokens"}},{"kind":"Field","name":{"kind":"Name","value":"cacheReadTokens"}},{"kind":"Field","name":{"kind":"Name","value":"cacheWriteTokens"}},{"kind":"Field","name":{"kind":"Name","value":"estimatedCostUsd"}},{"kind":"Field","name":{"kind":"Name","value":"unpricedTokens"}}]}}]} as unknown as DocumentNode<AgentUsageSumsFragment, unknown>;
export const RouteFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"RouteFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ApplicationRoute"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"access"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"listenPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"redirectTo"}},{"kind":"Field","name":{"kind":"Name","value":"proof"}},{"kind":"Field","name":{"kind":"Name","value":"failedReads"}},{"kind":"Field","name":{"kind":"Name","value":"proofRecordName"}},{"kind":"Field","name":{"kind":"Name","value":"proofRecordValue"}},{"kind":"Field","name":{"kind":"Name","value":"machineConsent"}},{"kind":"Field","name":{"kind":"Name","value":"certificateNotAfter"}},{"kind":"Field","name":{"kind":"Name","value":"waitsFor"}},{"kind":"Field","name":{"kind":"Name","value":"checkedAt"}},{"kind":"Field","name":{"kind":"Name","value":"requests"}},{"kind":"Field","name":{"kind":"Name","value":"bytesIn"}},{"kind":"Field","name":{"kind":"Name","value":"bytesOut"}},{"kind":"Field","name":{"kind":"Name","value":"refused"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}}]} as unknown as DocumentNode<RouteFieldsFragment, unknown>;
export const HostingRouteCheckReviewFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"HostingRouteCheckReviewFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"HostingRouteCheckRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"blocker"}},{"kind":"Field","name":{"kind":"Name","value":"routeId"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"access"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"listenPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"rule"}},{"kind":"Field","name":{"kind":"Name","value":"receipt"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"routeId"}},{"kind":"Field","name":{"kind":"Name","value":"checkedAt"}},{"kind":"Field","name":{"kind":"Name","value":"observation"}},{"kind":"Field","name":{"kind":"Name","value":"proof"}},{"kind":"Field","name":{"kind":"Name","value":"failedReads"}},{"kind":"Field","name":{"kind":"Name","value":"waitsFor"}}]}}]}}]} as unknown as DocumentNode<HostingRouteCheckReviewFieldsFragment, unknown>;
export const HostingRouteRemovalRequestFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"HostingRouteRemovalRequestFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"HostingRouteRemovalRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"reviewPath"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"blocker"}},{"kind":"Field","name":{"kind":"Name","value":"receipt"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"routeId"}},{"kind":"Field","name":{"kind":"Name","value":"removedAt"}}]}}]}}]} as unknown as DocumentNode<HostingRouteRemovalRequestFieldsFragment, unknown>;
export const HostingRouteRequestReviewFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"HostingRouteRequestReviewFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"HostingRouteRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"blocker"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"publishedPort"}},{"kind":"Field","name":{"kind":"Name","value":"access"}},{"kind":"Field","name":{"kind":"Name","value":"sameSiteAsHub"}},{"kind":"Field","name":{"kind":"Name","value":"routeId"}},{"kind":"Field","name":{"kind":"Name","value":"waitsFor"}}]}}]} as unknown as DocumentNode<HostingRouteRequestReviewFieldsFragment, unknown>;
export const OverrideSlotValueFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"OverrideSlotValue"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePortValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"service"}},{"kind":"Field","name":{"kind":"Name","value":"publishedPort"}},{"kind":"Field","name":{"kind":"Name","value":"containerPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"bindScope"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideBooleanValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideIntegerValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"number"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideChoiceValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"choice"}}]}}]}}]} as unknown as DocumentNode<OverrideSlotValueFragment, unknown>;
export const ExactCatalogueOverridePlanFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ExactCatalogueOverridePlan"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePlan"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"digest"}},{"kind":"Field","name":{"kind":"Name","value":"entryId"}},{"kind":"Field","name":{"kind":"Name","value":"entryName"}},{"kind":"Field","name":{"kind":"Name","value":"entryVersion"}},{"kind":"Field","name":{"kind":"Name","value":"recipeRevision"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"imageDigests"}},{"kind":"Field","name":{"kind":"Name","value":"effective"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"slot"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"default"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"OverrideSlotValue"}}]}},{"kind":"Field","name":{"kind":"Name","value":"effective"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"OverrideSlotValue"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"OverrideSlotValue"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePortValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"service"}},{"kind":"Field","name":{"kind":"Name","value":"publishedPort"}},{"kind":"Field","name":{"kind":"Name","value":"containerPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"bindScope"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideBooleanValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideIntegerValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"number"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideChoiceValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"choice"}}]}}]}}]} as unknown as DocumentNode<ExactCatalogueOverridePlanFragment, unknown>;
export const CatalogueBrowserOverrideRequestFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CatalogueBrowserOverrideRequest"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"blocker"}},{"kind":"Field","name":{"kind":"Name","value":"reviewPath"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"plan"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ExactCatalogueOverridePlan"}}]}},{"kind":"Field","name":{"kind":"Name","value":"admission"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"readAt"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"jobId"}},{"kind":"Field","name":{"kind":"Name","value":"jobState"}},{"kind":"Field","name":{"kind":"Name","value":"outcome"}},{"kind":"Field","name":{"kind":"Name","value":"health"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"OverrideSlotValue"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePortValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"service"}},{"kind":"Field","name":{"kind":"Name","value":"publishedPort"}},{"kind":"Field","name":{"kind":"Name","value":"containerPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"bindScope"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideBooleanValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideIntegerValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"number"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideChoiceValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"choice"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ExactCatalogueOverridePlan"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePlan"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"digest"}},{"kind":"Field","name":{"kind":"Name","value":"entryId"}},{"kind":"Field","name":{"kind":"Name","value":"entryName"}},{"kind":"Field","name":{"kind":"Name","value":"entryVersion"}},{"kind":"Field","name":{"kind":"Name","value":"recipeRevision"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"imageDigests"}},{"kind":"Field","name":{"kind":"Name","value":"effective"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"slot"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"default"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"OverrideSlotValue"}}]}},{"kind":"Field","name":{"kind":"Name","value":"effective"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"OverrideSlotValue"}}]}}]}}]}}]} as unknown as DocumentNode<CatalogueBrowserOverrideRequestFragment, unknown>;
export const DockerCheckConfigFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"DockerCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DockerConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"container"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}}]} as unknown as DocumentNode<DockerCheckConfigFragment, unknown>;
export const SystemdCheckConfigFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"SystemdCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"SystemdConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"unit"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}}]} as unknown as DocumentNode<SystemdCheckConfigFragment, unknown>;
export const SnmpCheckConfigFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"SnmpCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"SnmpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"version"}},{"kind":"Field","name":{"kind":"Name","value":"oid"}},{"kind":"Field","name":{"kind":"Name","value":"expected"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}}]} as unknown as DocumentNode<SnmpCheckConfigFragment, unknown>;
export const TailscalePingCheckConfigFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"TailscalePingCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"TailscalePingConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"target"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}}]} as unknown as DocumentNode<TailscalePingCheckConfigFragment, unknown>;
export const CheckFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CheckFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Check"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"parent"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}},{"kind":"Field","name":{"kind":"Name","value":"type"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"intervalSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"retries"}},{"kind":"Field","name":{"kind":"Name","value":"retryIntervalSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"degradedThresholdMs"}},{"kind":"Field","name":{"kind":"Name","value":"invert"}},{"kind":"Field","name":{"kind":"Name","value":"paused"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"certificateDaysLeft"}},{"kind":"Field","name":{"kind":"Name","value":"domainDaysLeft"}},{"kind":"Field","name":{"kind":"Name","value":"lastHeartbeat"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"responseTimeMs"}},{"kind":"Field","name":{"kind":"Name","value":"message"}}]}},{"kind":"Field","name":{"kind":"Name","value":"config"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"IcmpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}},{"kind":"Field","name":{"kind":"Name","value":"ipVersion"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"TcpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"TlsConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"serverName"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"HttpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"method"}},{"kind":"Field","name":{"kind":"Name","value":"headers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"value"}}]}},{"kind":"Field","name":{"kind":"Name","value":"body"}},{"kind":"Field","name":{"kind":"Name","value":"maxRedirects"}},{"kind":"Field","name":{"kind":"Name","value":"acceptedStatus"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"from"}},{"kind":"Field","name":{"kind":"Name","value":"to"}}]}},{"kind":"Field","name":{"kind":"Name","value":"keyword"}},{"kind":"Field","name":{"kind":"Name","value":"jsonQuery"}},{"kind":"Field","name":{"kind":"Name","value":"jsonExpected"}},{"kind":"Field","name":{"kind":"Name","value":"authKind"}},{"kind":"Field","name":{"kind":"Name","value":"verifyTls"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DnsConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"recordType"}},{"kind":"Field","name":{"kind":"Name","value":"resolver"}},{"kind":"Field","name":{"kind":"Name","value":"expected"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"PushConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pushPath"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"GroupConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"children"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DomainExpiryConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"domain"}},{"kind":"Field","name":{"kind":"Name","value":"warnDays"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"DockerCheckConfig"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"SystemdCheckConfig"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"SnmpCheckConfig"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"TailscalePingCheckConfig"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"DockerCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DockerConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"container"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"SystemdCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"SystemdConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"unit"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"SnmpCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"SnmpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"version"}},{"kind":"Field","name":{"kind":"Name","value":"oid"}},{"kind":"Field","name":{"kind":"Name","value":"expected"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"TailscalePingCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"TailscalePingConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"target"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}}]} as unknown as DocumentNode<CheckFieldsFragment, unknown>;
export const CodeBotFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CodeBotFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Bot"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"handle"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"projectId"}},{"kind":"Field","name":{"kind":"Name","value":"repositoryId"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}},{"kind":"Field","name":{"kind":"Name","value":"instructions"}},{"kind":"Field","name":{"kind":"Name","value":"schedule"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"time"}},{"kind":"Field","name":{"kind":"Name","value":"days"}},{"kind":"Field","name":{"kind":"Name","value":"everyHours"}},{"kind":"Field","name":{"kind":"Name","value":"timeZone"}}]}},{"kind":"Field","name":{"kind":"Name","value":"events"}},{"kind":"Field","name":{"kind":"Name","value":"askers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"account"}},{"kind":"Field","name":{"kind":"Name","value":"login"}}]}},{"kind":"Field","name":{"kind":"Name","value":"workers"}},{"kind":"Field","name":{"kind":"Name","value":"workerCaution"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"reasonUntil"}},{"kind":"Field","name":{"kind":"Name","value":"nextAt"}},{"kind":"Field","name":{"kind":"Name","value":"upcoming"}},{"kind":"Field","name":{"kind":"Name","value":"activeRun"}},{"kind":"Field","name":{"kind":"Name","value":"activeWorkers"}},{"kind":"Field","name":{"kind":"Name","value":"skippedWhilePaused"}},{"kind":"Field","name":{"kind":"Name","value":"terms"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"hubLoadWarning"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"changedAt"}}]}}]} as unknown as DocumentNode<CodeBotFieldsFragment, unknown>;
export const CodeBotTriggerFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CodeBotTriggerFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"BotTrigger"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"bot"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"reference"}},{"kind":"Field","name":{"kind":"Name","value":"repositoryId"}},{"kind":"Field","name":{"kind":"Name","value":"author"}},{"kind":"Field","name":{"kind":"Name","value":"authorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"outcome"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"thread"}}]}}]} as unknown as DocumentNode<CodeBotTriggerFieldsFragment, unknown>;
export const MobileThreadSummaryFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"MobileThreadSummary"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadSummary"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"onHub"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"activityAt"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"question"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"request"}},{"kind":"Field","name":{"kind":"Name","value":"text"}},{"kind":"Field","name":{"kind":"Name","value":"choices"}}]}}]}}]} as unknown as DocumentNode<MobileThreadSummaryFragment, unknown>;
export const MobileLaunchReceiptFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"MobileLaunchReceipt"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadLaunchReceipt"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"launch"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"cause"}},{"kind":"Field","name":{"kind":"Name","value":"thread"}},{"kind":"Field","name":{"kind":"Name","value":"binding"}},{"kind":"Field","name":{"kind":"Name","value":"firstCommand"}}]}}]} as unknown as DocumentNode<MobileLaunchReceiptFragment, unknown>;
export const MobileCommandReceiptFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"MobileCommandReceipt"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadCommandReceipt"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"command"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"cause"}}]}}]} as unknown as DocumentNode<MobileCommandReceiptFragment, unknown>;
export const CodeSessionFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CodeSessionFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentSessionReference"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"sessionId"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"startedAt"}},{"kind":"Field","name":{"kind":"Name","value":"activityAt"}},{"kind":"Field","name":{"kind":"Name","value":"importedAt"}},{"kind":"Field","name":{"kind":"Name","value":"listed"}}]}}]} as unknown as DocumentNode<CodeSessionFieldsFragment, unknown>;
export const ContainerInventoryFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ContainerInventory"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Container"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"actionsAvailable"}},{"kind":"Field","name":{"kind":"Name","value":"managedApplicationId"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"image"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"health"}},{"kind":"Field","name":{"kind":"Name","value":"ports"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"composeProject"}},{"kind":"Field","name":{"kind":"Name","value":"composeService"}},{"kind":"Field","name":{"kind":"Name","value":"composeWorkingDir"}},{"kind":"Field","name":{"kind":"Name","value":"composeFiles"}},{"kind":"Field","name":{"kind":"Name","value":"composeProjectState"}},{"kind":"Field","name":{"kind":"Name","value":"composeAdopted"}},{"kind":"Field","name":{"kind":"Name","value":"composeAdoptedWorkingDir"}},{"kind":"Field","name":{"kind":"Name","value":"composeAdoptedFiles"}}]}}]} as unknown as DocumentNode<ContainerInventoryFragment, unknown>;
export const WebInterfaceFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WebInterfaceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebInterface"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"openIn"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedFingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedAt"}}]}}]} as unknown as DocumentNode<WebInterfaceFieldsFragment, unknown>;
export const WebInterfaceSuggestionFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WebInterfaceSuggestionFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebInterfaceSuggestion"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"checkId"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"label"}}]}}]} as unknown as DocumentNode<WebInterfaceSuggestionFieldsFragment, unknown>;
export const DeviceDetailFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"DeviceDetailFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Device"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"host"}},{"kind":"Field","name":{"kind":"Name","value":"ip"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"distribution"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}},{"kind":"Field","name":{"kind":"Name","value":"maintenance"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"site"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"ssh"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"auth"}},{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}},{"kind":"Field","name":{"kind":"Name","value":"hostKey"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"algorithm"}},{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"macAddress"}},{"kind":"Field","name":{"kind":"Name","value":"metricsSource"}},{"kind":"Field","name":{"kind":"Name","value":"metricsStale"}},{"kind":"Field","name":{"kind":"Name","value":"daemonVersion"}},{"kind":"Field","name":{"kind":"Name","value":"daemonNeed"}},{"kind":"Field","name":{"kind":"Name","value":"sessionLimit"}},{"kind":"Field","name":{"kind":"Name","value":"accessWarnings"}},{"kind":"Field","name":{"kind":"Name","value":"rdp"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"domain"}},{"kind":"Field","name":{"kind":"Name","value":"security"}},{"kind":"Field","name":{"kind":"Name","value":"ignoreCertificate"}},{"kind":"Field","name":{"kind":"Name","value":"resizeMethod"}},{"kind":"Field","name":{"kind":"Name","value":"audioOut"}},{"kind":"Field","name":{"kind":"Name","value":"microphone"}},{"kind":"Field","name":{"kind":"Name","value":"sharedDrive"}},{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}},{"kind":"Field","name":{"kind":"Name","value":"serverCertificate"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"subject"}},{"kind":"Field","name":{"kind":"Name","value":"notAfter"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"vnc"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}},{"kind":"Field","name":{"kind":"Name","value":"credentialSource"}},{"kind":"Field","name":{"kind":"Name","value":"serverCertificate"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"subject"}},{"kind":"Field","name":{"kind":"Name","value":"notAfter"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"transfer"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"upload"}},{"kind":"Field","name":{"kind":"Name","value":"download"}},{"kind":"Field","name":{"kind":"Name","value":"copy"}},{"kind":"Field","name":{"kind":"Name","value":"paste"}}]}},{"kind":"Field","name":{"kind":"Name","value":"webInterfaces"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"WebInterfaceFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"webInterfaceSuggestions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"WebInterfaceSuggestionFields"}}]}},{"kind":"Field","alias":{"kind":"Name","value":"day"},"name":{"kind":"Name","value":"uptime"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"window"},"value":{"kind":"EnumValue","value":"DAY"}}]},{"kind":"Field","alias":{"kind":"Name","value":"week"},"name":{"kind":"Name","value":"uptime"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"window"},"value":{"kind":"EnumValue","value":"WEEK"}}]},{"kind":"Field","alias":{"kind":"Name","value":"month"},"name":{"kind":"Name","value":"uptime"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"window"},"value":{"kind":"EnumValue","value":"MONTH"}}]}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WebInterfaceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebInterface"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"openIn"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedFingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedAt"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WebInterfaceSuggestionFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebInterfaceSuggestion"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"checkId"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"label"}}]}}]} as unknown as DocumentNode<DeviceDetailFieldsFragment, unknown>;
export const CardReadingsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CardReadings"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Readings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"cpuPercent"}},{"kind":"Field","name":{"kind":"Name","value":"memoryPercent"}},{"kind":"Field","name":{"kind":"Name","value":"diskPercent"}},{"kind":"Field","name":{"kind":"Name","value":"diskMount"}},{"kind":"Field","name":{"kind":"Name","value":"otherDrives"}},{"kind":"Field","name":{"kind":"Name","value":"vramPercent"}},{"kind":"Field","name":{"kind":"Name","value":"vramGpu"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"index"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"vendor"}},{"kind":"Field","name":{"kind":"Name","value":"hasVram"}}]}}]}}]} as unknown as DocumentNode<CardReadingsFragment, unknown>;
export const HostingComputePolicyFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"HostingComputePolicy"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DevicePolicy"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}},{"kind":"Field","name":{"kind":"Name","value":"memorySharePercent"}},{"kind":"Field","name":{"kind":"Name","value":"diskSharePercent"}},{"kind":"Field","name":{"kind":"Name","value":"quietHours"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"start"}},{"kind":"Field","name":{"kind":"Name","value":"end"}},{"kind":"Field","name":{"kind":"Name","value":"timeZone"}}]}},{"kind":"Field","name":{"kind":"Name","value":"mainsOnly"}},{"kind":"Field","name":{"kind":"Name","value":"idleOnly"}},{"kind":"Field","name":{"kind":"Name","value":"isDefault"}},{"kind":"Field","name":{"kind":"Name","value":"takesModelWork"}},{"kind":"Field","name":{"kind":"Name","value":"stopReason"}}]}}]} as unknown as DocumentNode<HostingComputePolicyFragment, unknown>;
export const CopyFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CopyFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ModelCopy"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"origin"}},{"kind":"Field","name":{"kind":"Name","value":"format"}},{"kind":"Field","name":{"kind":"Name","value":"quantisation"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"sizeBytes"}},{"kind":"Field","name":{"kind":"Name","value":"fileCount"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"progress"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"bytes"}},{"kind":"Field","name":{"kind":"Name","value":"totalBytes"}},{"kind":"Field","name":{"kind":"Name","value":"bytesPerSecond"}},{"kind":"Field","name":{"kind":"Name","value":"secondsLeft"}}]}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"load"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"idleSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"pinned"}},{"kind":"Field","name":{"kind":"Name","value":"readAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}}]} as unknown as DocumentNode<CopyFieldsFragment, unknown>;
export const DeliveryFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"DeliveryFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Delivery"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"channelId"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"ok"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"code"}}]}}]} as unknown as DocumentNode<DeliveryFieldsFragment, unknown>;
export const NotificationChannelFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"NotificationChannelFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"NotificationChannel"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"onByDefault"}},{"kind":"Field","name":{"kind":"Name","value":"settings"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebhookSettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"origin"}},{"kind":"Field","name":{"kind":"Name","value":"method"}},{"kind":"Field","name":{"kind":"Name","value":"headerNames"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"NtfySettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"server"}},{"kind":"Field","name":{"kind":"Name","value":"priority"}},{"kind":"Field","name":{"kind":"Name","value":"tokenStored"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"EmailSettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"host"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"security"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"from"}},{"kind":"Field","name":{"kind":"Name","value":"to"}},{"kind":"Field","name":{"kind":"Name","value":"passwordStored"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AppriseSettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"server"}},{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"template"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"body"}}]}},{"kind":"Field","name":{"kind":"Name","value":"lastDelivery"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"DeliveryFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"DeliveryFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Delivery"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"channelId"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"ok"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"code"}}]}}]} as unknown as DocumentNode<NotificationChannelFieldsFragment, unknown>;
export const NotificationSettingsFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"NotificationSettingsFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"NotificationSettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"certificateDays"}},{"kind":"Field","name":{"kind":"Name","value":"template"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"body"}}]}},{"kind":"Field","name":{"kind":"Name","value":"placeholders"}}]}}]} as unknown as DocumentNode<NotificationSettingsFieldsFragment, unknown>;
export const ResourceFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ResourceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ProjectResource"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"foundAt"}},{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"evidence"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sign"}},{"kind":"Field","name":{"kind":"Name","value":"path"}}]}}]}}]} as unknown as DocumentNode<ResourceFieldsFragment, unknown>;
export const ProjectFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ProjectFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Project"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"slug"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"subjectKey"}},{"kind":"Field","name":{"kind":"Name","value":"syncedAt"}},{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"fullName"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"defaultBranch"}},{"kind":"Field","name":{"kind":"Name","value":"private"}},{"kind":"Field","name":{"kind":"Name","value":"archived"}},{"kind":"Field","name":{"kind":"Name","value":"fork"}},{"kind":"Field","name":{"kind":"Name","value":"description"}},{"kind":"Field","name":{"kind":"Name","value":"leftOut"}},{"kind":"Field","name":{"kind":"Name","value":"gone"}},{"kind":"Field","name":{"kind":"Name","value":"primaryLanguage"}},{"kind":"Field","name":{"kind":"Name","value":"stars"}},{"kind":"Field","name":{"kind":"Name","value":"sizeKib"}},{"kind":"Field","name":{"kind":"Name","value":"lastCommitAt"}},{"kind":"Field","name":{"kind":"Name","value":"commitCount"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"resources"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ResourceFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ResourceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ProjectResource"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"foundAt"}},{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"evidence"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sign"}},{"kind":"Field","name":{"kind":"Name","value":"path"}}]}}]}}]} as unknown as DocumentNode<ProjectFieldsFragment, unknown>;
export const PreviewSizesFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"PreviewSizes"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Project"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"preview"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"mediaType"}},{"kind":"Field","name":{"kind":"Name","value":"byteSize"}}]}}]}}]}}]} as unknown as DocumentNode<PreviewSizesFragment, unknown>;
export const ForgeReadFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgeReadFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ForgeRead"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"stale"}},{"kind":"Field","name":{"kind":"Name","value":"problem"}}]}}]} as unknown as DocumentNode<ForgeReadFieldsFragment, unknown>;
export const ForgePageFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgePageFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"PageInfo"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}}]} as unknown as DocumentNode<ForgePageFieldsFragment, unknown>;
export const CommitChecksFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CommitChecksFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CommitChecks"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"passed"}},{"kind":"Field","name":{"kind":"Name","value":"failed"}},{"kind":"Field","name":{"kind":"Name","value":"pending"}},{"kind":"Field","name":{"kind":"Name","value":"failing"}}]}}]} as unknown as DocumentNode<CommitChecksFieldsFragment, unknown>;
export const CommitFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CommitFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Commit"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sha"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"authorName"}},{"kind":"Field","name":{"kind":"Name","value":"authorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"committedAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"checks"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CommitChecksFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CommitChecksFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CommitChecks"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"passed"}},{"kind":"Field","name":{"kind":"Name","value":"failed"}},{"kind":"Field","name":{"kind":"Name","value":"pending"}},{"kind":"Field","name":{"kind":"Name","value":"failing"}}]}}]} as unknown as DocumentNode<CommitFieldsFragment, unknown>;
export const PullRequestFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"PullRequestFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"PullRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"number"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"draft"}},{"kind":"Field","name":{"kind":"Name","value":"authorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"headBranch"}},{"kind":"Field","name":{"kind":"Name","value":"headSha"}},{"kind":"Field","name":{"kind":"Name","value":"baseBranch"}},{"kind":"Field","name":{"kind":"Name","value":"fromFork"}},{"kind":"Field","name":{"kind":"Name","value":"headRepository"}},{"kind":"Field","name":{"kind":"Name","value":"labels"}},{"kind":"Field","name":{"kind":"Name","value":"updatedAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"mergeability"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"canMerge"}}]}},{"kind":"Field","name":{"kind":"Name","value":"checks"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CommitChecksFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CommitChecksFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CommitChecks"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"passed"}},{"kind":"Field","name":{"kind":"Name","value":"failed"}},{"kind":"Field","name":{"kind":"Name","value":"pending"}},{"kind":"Field","name":{"kind":"Name","value":"failing"}}]}}]} as unknown as DocumentNode<PullRequestFieldsFragment, unknown>;
export const IssueFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"IssueFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Issue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"number"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"open"}},{"kind":"Field","name":{"kind":"Name","value":"closeReason"}},{"kind":"Field","name":{"kind":"Name","value":"authorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"labels"}},{"kind":"Field","name":{"kind":"Name","value":"assignees"}},{"kind":"Field","name":{"kind":"Name","value":"comments"}},{"kind":"Field","name":{"kind":"Name","value":"updatedAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"body"}},{"kind":"Field","name":{"kind":"Name","value":"bodyCut"}}]}}]} as unknown as DocumentNode<IssueFieldsFragment, unknown>;
export const IssueCommentFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"IssueCommentFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"IssueComment"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"authorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"body"}},{"kind":"Field","name":{"kind":"Name","value":"bodyCut"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}}]}}]} as unknown as DocumentNode<IssueCommentFieldsFragment, unknown>;
export const WorkflowRunFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WorkflowRunFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WorkflowRun"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"runNumber"}},{"kind":"Field","name":{"kind":"Name","value":"event"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"conclusion"}},{"kind":"Field","name":{"kind":"Name","value":"branch"}},{"kind":"Field","name":{"kind":"Name","value":"headSha"}},{"kind":"Field","name":{"kind":"Name","value":"commitTitle"}},{"kind":"Field","name":{"kind":"Name","value":"actorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"fromFork"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"rerunnable"}},{"kind":"Field","name":{"kind":"Name","value":"failedJobsRerunnable"}},{"kind":"Field","name":{"kind":"Name","value":"cancellable"}}]}}]} as unknown as DocumentNode<WorkflowRunFieldsFragment, unknown>;
export const VpnNodeFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"VpnNodeFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"VpnNode"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"role"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}},{"kind":"Field","name":{"kind":"Name","value":"routes"}},{"kind":"Field","name":{"kind":"Name","value":"waitingRoutes"}},{"kind":"Field","name":{"kind":"Name","value":"online"}},{"kind":"Field","name":{"kind":"Name","value":"lastSeen"}},{"kind":"Field","name":{"kind":"Name","value":"keyExpiry"}},{"kind":"Field","name":{"kind":"Name","value":"keyState"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"relayRegion"}},{"kind":"Field","name":{"kind":"Name","value":"inAnima"}},{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}}]} as unknown as DocumentNode<VpnNodeFieldsFragment, unknown>;
export const VpnPictureFieldsFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"VpnPictureFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"VpnPicture"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"readAt"}},{"kind":"Field","name":{"kind":"Name","value":"fresh"}},{"kind":"Field","name":{"kind":"Name","value":"hub"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"VpnNodeFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"sites"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"site"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"subnet"}}]}},{"kind":"Field","name":{"kind":"Name","value":"router"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"VpnNodeFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"relayRegion"}},{"kind":"Field","name":{"kind":"Name","value":"hasPingCheck"}},{"kind":"Field","name":{"kind":"Name","value":"waitingRouter"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"VpnNodeFields"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"VpnNodeFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"broker"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"VpnNodeFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"VpnNode"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"role"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}},{"kind":"Field","name":{"kind":"Name","value":"routes"}},{"kind":"Field","name":{"kind":"Name","value":"waitingRoutes"}},{"kind":"Field","name":{"kind":"Name","value":"online"}},{"kind":"Field","name":{"kind":"Name","value":"lastSeen"}},{"kind":"Field","name":{"kind":"Name","value":"keyExpiry"}},{"kind":"Field","name":{"kind":"Name","value":"keyState"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"relayRegion"}},{"kind":"Field","name":{"kind":"Name","value":"inAnima"}},{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}}]} as unknown as DocumentNode<VpnPictureFieldsFragment, unknown>;
export const RunningJobFragmentDoc = {"kind":"Document","definitions":[{"kind":"FragmentDefinition","name":{"kind":"Name","value":"RunningJob"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WorkJob"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"type"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"projectId"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"claimedAt"}},{"kind":"Field","name":{"kind":"Name","value":"placement"}}]}}]} as unknown as DocumentNode<RunningJobFragment, unknown>;
export const LoginDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"Login"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"LoginInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"login"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"token"}}]}}]}}]} as unknown as DocumentNode<LoginMutation, LoginMutationVariables>;
export const SignInBrowserDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SignInBrowser"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"LoginInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"signInBrowser"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}}]}}]}}]} as unknown as DocumentNode<SignInBrowserMutation, SignInBrowserMutationVariables>;
export const ClaimDeviceTokenDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ClaimDeviceToken"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"claim"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"claimDeviceToken"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"claim"},"value":{"kind":"Variable","name":{"kind":"Name","value":"claim"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"token"}}]}}]}}]} as unknown as DocumentNode<ClaimDeviceTokenMutation, ClaimDeviceTokenMutationVariables>;
export const IssueCommandLineTokenDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"IssueCommandLineToken"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"computer"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"issueCommandLineToken"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"computer"},"value":{"kind":"Variable","name":{"kind":"Name","value":"computer"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"token"}}]}}]}}]} as unknown as DocumentNode<IssueCommandLineTokenMutation, IssueCommandLineTokenMutationVariables>;
export const LogoutDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"Logout"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"logout"}}]}}]} as unknown as DocumentNode<LogoutMutation, LogoutMutationVariables>;
export const MeDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Me"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"me"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"totpEnabled"}}]}}]}}]} as unknown as DocumentNode<MeQuery, MeQueryVariables>;
export const CommandLineSignInDetailsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CommandLineSignInDetails"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"userCode"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"commandLineSignIn"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"userCode"},"value":{"kind":"Variable","name":{"kind":"Name","value":"userCode"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"computer"}},{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}}]}}]}}]} as unknown as DocumentNode<CommandLineSignInDetailsMutation, CommandLineSignInDetailsMutationVariables>;
export const ApproveCommandLineSignInDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ApproveCommandLineSignIn"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"userCode"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"approve"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"approveCommandLineSignIn"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"userCode"},"value":{"kind":"Variable","name":{"kind":"Name","value":"userCode"}}},{"kind":"Argument","name":{"kind":"Name","value":"approve"},"value":{"kind":"Variable","name":{"kind":"Name","value":"approve"}}}]}]}}]} as unknown as DocumentNode<ApproveCommandLineSignInMutation, ApproveCommandLineSignInMutationVariables>;
export const CommandLineSessionsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CommandLineSessions"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"offset"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"commandLineSessions"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"offset"},"value":{"kind":"Variable","name":{"kind":"Name","value":"offset"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"computer"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"lastUsedAt"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"linked"}},{"kind":"Field","name":{"kind":"Name","value":"current"}}]}}]}}]} as unknown as DocumentNode<CommandLineSessionsQuery, CommandLineSessionsQueryVariables>;
export const RevokeCommandLineSessionDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"RevokeCommandLineSession"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"revokeCommandLineSession"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}]}]}}]} as unknown as DocumentNode<RevokeCommandLineSessionMutation, RevokeCommandLineSessionMutationVariables>;
export const AgentUsageDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"AgentUsage"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"filter"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"AgentUsageFilter"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"everything"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"AgentUsageFilter"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"everyone"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"AgentUsageFilter"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","alias":{"kind":"Name","value":"days"},"name":{"kind":"Name","value":"agentUsage"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"filter"},"value":{"kind":"Variable","name":{"kind":"Name","value":"filter"}}},{"kind":"Argument","name":{"kind":"Name","value":"by"},"value":{"kind":"ListValue","values":[{"kind":"EnumValue","value":"DAY"},{"kind":"EnumValue","value":"SOURCE"},{"kind":"EnumValue","value":"MODEL"}]}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"firstDay"}},{"kind":"Field","name":{"kind":"Name","value":"lastDay"}},{"kind":"Field","name":{"kind":"Name","value":"pricesAsOf"}},{"kind":"Field","name":{"kind":"Name","value":"rows"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"AgentUsageSums"}},{"kind":"Field","name":{"kind":"Name","value":"source"}},{"kind":"Field","name":{"kind":"Name","value":"model"}},{"kind":"Field","name":{"kind":"Name","value":"day"}}]}},{"kind":"Field","name":{"kind":"Name","value":"total"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"AgentUsageSums"}}]}}]}},{"kind":"Field","alias":{"kind":"Name","value":"models"},"name":{"kind":"Name","value":"agentUsage"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"filter"},"value":{"kind":"Variable","name":{"kind":"Name","value":"filter"}}},{"kind":"Argument","name":{"kind":"Name","value":"by"},"value":{"kind":"ListValue","values":[{"kind":"EnumValue","value":"SOURCE"},{"kind":"EnumValue","value":"MODEL"}]}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"rows"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"AgentUsageSums"}},{"kind":"Field","name":{"kind":"Name","value":"source"}},{"kind":"Field","name":{"kind":"Name","value":"model"}}]}}]}},{"kind":"Field","alias":{"kind":"Name","value":"devices"},"name":{"kind":"Name","value":"agentUsage"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"filter"},"value":{"kind":"Variable","name":{"kind":"Name","value":"filter"}}},{"kind":"Argument","name":{"kind":"Name","value":"by"},"value":{"kind":"ListValue","values":[{"kind":"EnumValue","value":"DEVICE"}]}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"rows"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"AgentUsageSums"}},{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"devices"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"distribution"}},{"kind":"Field","name":{"kind":"Name","value":"batteries"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"state"}}]}}]}}]}}]}},{"kind":"Field","alias":{"kind":"Name","value":"repositories"},"name":{"kind":"Name","value":"agentUsage"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"filter"},"value":{"kind":"Variable","name":{"kind":"Name","value":"everything"}}},{"kind":"Argument","name":{"kind":"Name","value":"by"},"value":{"kind":"ListValue","values":[{"kind":"EnumValue","value":"REPOSITORY"}]}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"rowsLeftOut"}},{"kind":"Field","name":{"kind":"Name","value":"rows"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"AgentUsageSums"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}}]}},{"kind":"Field","name":{"kind":"Name","value":"total"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"AgentUsageSums"}}]}}]}},{"kind":"Field","alias":{"kind":"Name","value":"newest"},"name":{"kind":"Name","value":"agentUsage"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"filter"},"value":{"kind":"Variable","name":{"kind":"Name","value":"everything"}}},{"kind":"Argument","name":{"kind":"Name","value":"by"},"value":{"kind":"ListValue","values":[{"kind":"EnumValue","value":"REPOSITORY"},{"kind":"EnumValue","value":"DAY"}]}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"rows"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"day"}}]}}]}},{"kind":"Field","alias":{"kind":"Name","value":"shares"},"name":{"kind":"Name","value":"agentUsage"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"filter"},"value":{"kind":"Variable","name":{"kind":"Name","value":"filter"}}},{"kind":"Argument","name":{"kind":"Name","value":"by"},"value":{"kind":"ListValue","values":[{"kind":"EnumValue","value":"DEVICE"},{"kind":"EnumValue","value":"SOURCE"}]}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"rows"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"AgentUsageSums"}},{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"source"}}]}}]}},{"kind":"Field","alias":{"kind":"Name","value":"everyone"},"name":{"kind":"Name","value":"agentUsage"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"filter"},"value":{"kind":"Variable","name":{"kind":"Name","value":"everyone"}}},{"kind":"Argument","name":{"kind":"Name","value":"by"},"value":{"kind":"ListValue","values":[]}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"accounts"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"key"}},{"kind":"Field","name":{"kind":"Name","value":"shortKey"}},{"kind":"Field","name":{"kind":"Name","value":"source"}},{"kind":"Field","name":{"kind":"Name","value":"profile"}},{"kind":"Field","name":{"kind":"Name","value":"plan"}},{"kind":"Field","name":{"kind":"Name","value":"reportedAt"}},{"kind":"Field","name":{"kind":"Name","value":"devices"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"limits"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"window"}},{"kind":"Field","name":{"kind":"Name","value":"usedPercent"}},{"kind":"Field","name":{"kind":"Name","value":"resetsAt"}},{"kind":"Field","name":{"kind":"Name","value":"reached"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"devices"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"distribution"}},{"kind":"Field","name":{"kind":"Name","value":"batteries"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"state"}}]}}]}}]}}]}},{"kind":"Field","alias":{"kind":"Name","value":"sessions"},"name":{"kind":"Name","value":"agentSessions"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"filter"},"value":{"kind":"Variable","name":{"kind":"Name","value":"filter"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"50"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sessionsLeftOut"}},{"kind":"Field","name":{"kind":"Name","value":"sessions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"distribution"}}]}},{"kind":"Field","name":{"kind":"Name","value":"source"}},{"kind":"Field","name":{"kind":"Name","value":"model"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"startedAt"}},{"kind":"Field","name":{"kind":"Name","value":"lastUseAt"}},{"kind":"Field","name":{"kind":"Name","value":"recent"}},{"kind":"Field","name":{"kind":"Name","value":"prompts"}},{"kind":"Field","name":{"kind":"Name","value":"toolCalls"}},{"kind":"Field","name":{"kind":"Name","value":"inputTokens"}},{"kind":"Field","name":{"kind":"Name","value":"outputTokens"}},{"kind":"Field","name":{"kind":"Name","value":"cacheReadTokens"}},{"kind":"Field","name":{"kind":"Name","value":"cacheWriteTokens"}},{"kind":"Field","name":{"kind":"Name","value":"estimatedCostUsd"}},{"kind":"Field","name":{"kind":"Name","value":"unpricedTokens"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"AgentUsageSums"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentUsageRow"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sessions"}},{"kind":"Field","name":{"kind":"Name","value":"prompts"}},{"kind":"Field","name":{"kind":"Name","value":"toolCalls"}},{"kind":"Field","name":{"kind":"Name","value":"inputTokens"}},{"kind":"Field","name":{"kind":"Name","value":"outputTokens"}},{"kind":"Field","name":{"kind":"Name","value":"cacheReadTokens"}},{"kind":"Field","name":{"kind":"Name","value":"cacheWriteTokens"}},{"kind":"Field","name":{"kind":"Name","value":"estimatedCostUsd"}},{"kind":"Field","name":{"kind":"Name","value":"unpricedTokens"}}]}}]} as unknown as DocumentNode<AgentUsageQuery, AgentUsageQueryVariables>;
export const ApiKeysDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ApiKeys"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"apiKeys"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"scope"}},{"kind":"Field","name":{"kind":"Name","value":"madeFor"}},{"kind":"Field","name":{"kind":"Name","value":"prefix"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"lastUsedAt"}}]}}]}}]} as unknown as DocumentNode<ApiKeysQuery, ApiKeysQueryVariables>;
export const CreateApiKeyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CreateApiKey"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ApiKeyInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"createApiKey"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"key"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"scope"}},{"kind":"Field","name":{"kind":"Name","value":"madeFor"}},{"kind":"Field","name":{"kind":"Name","value":"prefix"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"lastUsedAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"secret"}}]}}]}}]} as unknown as DocumentNode<CreateApiKeyMutation, CreateApiKeyMutationVariables>;
export const RevokeApiKeyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"RevokeApiKey"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"revokeApiKey"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}]}]}}]} as unknown as DocumentNode<RevokeApiKeyMutation, RevokeApiKeyMutationVariables>;
export const RouteMachinesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"RouteMachines"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"devices"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"200"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"ssh"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}}]}}]}}]}}]}}]}}]} as unknown as DocumentNode<RouteMachinesQuery, RouteMachinesQueryVariables>;
export const AddApplicationRouteDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"AddApplicationRoute"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ApplicationRouteInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"addApplicationRoute"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"route"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"RouteFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"sameSiteAsHub"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"RouteFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ApplicationRoute"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"access"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"listenPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"redirectTo"}},{"kind":"Field","name":{"kind":"Name","value":"proof"}},{"kind":"Field","name":{"kind":"Name","value":"failedReads"}},{"kind":"Field","name":{"kind":"Name","value":"proofRecordName"}},{"kind":"Field","name":{"kind":"Name","value":"proofRecordValue"}},{"kind":"Field","name":{"kind":"Name","value":"machineConsent"}},{"kind":"Field","name":{"kind":"Name","value":"certificateNotAfter"}},{"kind":"Field","name":{"kind":"Name","value":"waitsFor"}},{"kind":"Field","name":{"kind":"Name","value":"checkedAt"}},{"kind":"Field","name":{"kind":"Name","value":"requests"}},{"kind":"Field","name":{"kind":"Name","value":"bytesIn"}},{"kind":"Field","name":{"kind":"Name","value":"bytesOut"}},{"kind":"Field","name":{"kind":"Name","value":"refused"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}}]} as unknown as DocumentNode<AddApplicationRouteMutation, AddApplicationRouteMutationVariables>;
export const ApplicationRoutesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ApplicationRoutes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationRoutes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"RouteFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"devices"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"200"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"RouteFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ApplicationRoute"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"access"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"listenPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"redirectTo"}},{"kind":"Field","name":{"kind":"Name","value":"proof"}},{"kind":"Field","name":{"kind":"Name","value":"failedReads"}},{"kind":"Field","name":{"kind":"Name","value":"proofRecordName"}},{"kind":"Field","name":{"kind":"Name","value":"proofRecordValue"}},{"kind":"Field","name":{"kind":"Name","value":"machineConsent"}},{"kind":"Field","name":{"kind":"Name","value":"certificateNotAfter"}},{"kind":"Field","name":{"kind":"Name","value":"waitsFor"}},{"kind":"Field","name":{"kind":"Name","value":"checkedAt"}},{"kind":"Field","name":{"kind":"Name","value":"requests"}},{"kind":"Field","name":{"kind":"Name","value":"bytesIn"}},{"kind":"Field","name":{"kind":"Name","value":"bytesOut"}},{"kind":"Field","name":{"kind":"Name","value":"refused"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}}]} as unknown as DocumentNode<ApplicationRoutesQuery, ApplicationRoutesQueryVariables>;
export const CheckApplicationRouteDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CheckApplicationRoute"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"checkApplicationRoute"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"RouteFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"RouteFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ApplicationRoute"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"access"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"listenPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"redirectTo"}},{"kind":"Field","name":{"kind":"Name","value":"proof"}},{"kind":"Field","name":{"kind":"Name","value":"failedReads"}},{"kind":"Field","name":{"kind":"Name","value":"proofRecordName"}},{"kind":"Field","name":{"kind":"Name","value":"proofRecordValue"}},{"kind":"Field","name":{"kind":"Name","value":"machineConsent"}},{"kind":"Field","name":{"kind":"Name","value":"certificateNotAfter"}},{"kind":"Field","name":{"kind":"Name","value":"waitsFor"}},{"kind":"Field","name":{"kind":"Name","value":"checkedAt"}},{"kind":"Field","name":{"kind":"Name","value":"requests"}},{"kind":"Field","name":{"kind":"Name","value":"bytesIn"}},{"kind":"Field","name":{"kind":"Name","value":"bytesOut"}},{"kind":"Field","name":{"kind":"Name","value":"refused"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}}]} as unknown as DocumentNode<CheckApplicationRouteMutation, CheckApplicationRouteMutationVariables>;
export const RemoveApplicationRouteDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"RemoveApplicationRoute"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"removeApplicationRoute"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}]}]}}]} as unknown as DocumentNode<RemoveApplicationRouteMutation, RemoveApplicationRouteMutationVariables>;
export const ReviewHostingRouteCheckDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ReviewHostingRouteCheck"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hostingRouteCheckReview"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"HostingRouteCheckReviewFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"HostingRouteCheckReviewFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"HostingRouteCheckRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"blocker"}},{"kind":"Field","name":{"kind":"Name","value":"routeId"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"access"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"listenPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"rule"}},{"kind":"Field","name":{"kind":"Name","value":"receipt"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"routeId"}},{"kind":"Field","name":{"kind":"Name","value":"checkedAt"}},{"kind":"Field","name":{"kind":"Name","value":"observation"}},{"kind":"Field","name":{"kind":"Name","value":"proof"}},{"kind":"Field","name":{"kind":"Name","value":"failedReads"}},{"kind":"Field","name":{"kind":"Name","value":"waitsFor"}}]}}]}}]} as unknown as DocumentNode<ReviewHostingRouteCheckQuery, ReviewHostingRouteCheckQueryVariables>;
export const SavedProofForReviewDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"SavedProofForReview"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationRoute"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"access"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"listenPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"proof"}},{"kind":"Field","name":{"kind":"Name","value":"checkedAt"}}]}}]}}]} as unknown as DocumentNode<SavedProofForReviewQuery, SavedProofForReviewQueryVariables>;
export const ApproveHostingRouteCheckDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ApproveHostingRouteCheck"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"HostingRouteCheckApprovalInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"approveHostingRouteCheck"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"HostingRouteCheckReviewFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"HostingRouteCheckReviewFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"HostingRouteCheckRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"blocker"}},{"kind":"Field","name":{"kind":"Name","value":"routeId"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"access"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"listenPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"rule"}},{"kind":"Field","name":{"kind":"Name","value":"receipt"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"routeId"}},{"kind":"Field","name":{"kind":"Name","value":"checkedAt"}},{"kind":"Field","name":{"kind":"Name","value":"observation"}},{"kind":"Field","name":{"kind":"Name","value":"proof"}},{"kind":"Field","name":{"kind":"Name","value":"failedReads"}},{"kind":"Field","name":{"kind":"Name","value":"waitsFor"}}]}}]}}]} as unknown as DocumentNode<ApproveHostingRouteCheckMutation, ApproveHostingRouteCheckMutationVariables>;
export const ReviewHostingRouteRemovalDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ReviewHostingRouteRemoval"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hostingRouteRemovalReview"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"request"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"HostingRouteRemovalRequestFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"target"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"routeId"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"access"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"listenPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"redirectHost"}},{"kind":"Field","name":{"kind":"Name","value":"waitsFor"}},{"kind":"Field","name":{"kind":"Name","value":"localRecords"}}]}},{"kind":"Field","name":{"kind":"Name","value":"reviewDigest"}},{"kind":"Field","name":{"kind":"Name","value":"issue"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"HostingRouteRemovalRequestFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"HostingRouteRemovalRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"reviewPath"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"blocker"}},{"kind":"Field","name":{"kind":"Name","value":"receipt"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"routeId"}},{"kind":"Field","name":{"kind":"Name","value":"removedAt"}}]}}]}}]} as unknown as DocumentNode<ReviewHostingRouteRemovalQuery, ReviewHostingRouteRemovalQueryVariables>;
export const ApproveExactHostingRouteRemovalDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ApproveExactHostingRouteRemoval"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"HostingRouteRemovalApproval"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"approveHostingRouteRemoval"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"HostingRouteRemovalRequestFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"HostingRouteRemovalRequestFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"HostingRouteRemovalRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"reviewPath"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"blocker"}},{"kind":"Field","name":{"kind":"Name","value":"receipt"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"routeId"}},{"kind":"Field","name":{"kind":"Name","value":"removedAt"}}]}}]}}]} as unknown as DocumentNode<ApproveExactHostingRouteRemovalMutation, ApproveExactHostingRouteRemovalMutationVariables>;
export const VerifyRemovedHostingRouteDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"VerifyRemovedHostingRoute"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationRoute"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}}]}}]} as unknown as DocumentNode<VerifyRemovedHostingRouteQuery, VerifyRemovedHostingRouteQueryVariables>;
export const ReviewPrivateHostingRouteDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ReviewPrivateHostingRoute"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hostingRouteReview"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"HostingRouteRequestReviewFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"HostingRouteRequestReviewFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"HostingRouteRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"blocker"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"publishedPort"}},{"kind":"Field","name":{"kind":"Name","value":"access"}},{"kind":"Field","name":{"kind":"Name","value":"sameSiteAsHub"}},{"kind":"Field","name":{"kind":"Name","value":"routeId"}},{"kind":"Field","name":{"kind":"Name","value":"waitsFor"}}]}}]} as unknown as DocumentNode<ReviewPrivateHostingRouteQuery, ReviewPrivateHostingRouteQueryVariables>;
export const RegisterPrivateHostingRouteDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"RegisterPrivateHostingRoute"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"HostingRouteApprovalInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"approveHostingRouteRequest"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"HostingRouteRequestReviewFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"HostingRouteRequestReviewFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"HostingRouteRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"blocker"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"publishedPort"}},{"kind":"Field","name":{"kind":"Name","value":"access"}},{"kind":"Field","name":{"kind":"Name","value":"sameSiteAsHub"}},{"kind":"Field","name":{"kind":"Name","value":"routeId"}},{"kind":"Field","name":{"kind":"Name","value":"waitsFor"}}]}}]} as unknown as DocumentNode<RegisterPrivateHostingRouteMutation, RegisterPrivateHostingRouteMutationVariables>;
export const BuildersDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Builders"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"builders"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"platform"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"arch"}}]}},{"kind":"Field","name":{"kind":"Name","value":"online"}}]}}]}}]} as unknown as DocumentNode<BuildersQuery, BuildersQueryVariables>;
export const EnrolBuilderDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"EnrolBuilder"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"name"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"platform"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"BuilderPlatformInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enrolBuilder"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"name"},"value":{"kind":"Variable","name":{"kind":"Name","value":"name"}}},{"kind":"Argument","name":{"kind":"Name","value":"platform"},"value":{"kind":"Variable","name":{"kind":"Name","value":"platform"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"builder"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}},{"kind":"Field","name":{"kind":"Name","value":"token"}}]}}]}}]} as unknown as DocumentNode<EnrolBuilderMutation, EnrolBuilderMutationVariables>;
export const RevokeBuilderDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"RevokeBuilder"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"revokeBuilder"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}]}]}}]} as unknown as DocumentNode<RevokeBuilderMutation, RevokeBuilderMutationVariables>;
export const ClaimBuildJobDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ClaimBuildJob"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"platform"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"BuilderPlatformInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"claimBuildJob"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"platform"},"value":{"kind":"Variable","name":{"kind":"Name","value":"platform"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"target"}},{"kind":"Field","name":{"kind":"Name","value":"version"}},{"kind":"Field","name":{"kind":"Name","value":"commit"}}]}}]}}]} as unknown as DocumentNode<ClaimBuildJobMutation, ClaimBuildJobMutationVariables>;
export const ReportBuildJobDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ReportBuildJob"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"state"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"BuildJobState"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"logLines"}},"type":{"kind":"NonNullType","type":{"kind":"ListType","type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"failureReason"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"reportBuildJob"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"state"},"value":{"kind":"Variable","name":{"kind":"Name","value":"state"}}},{"kind":"Argument","name":{"kind":"Name","value":"logLines"},"value":{"kind":"Variable","name":{"kind":"Name","value":"logLines"}}},{"kind":"Argument","name":{"kind":"Name","value":"failureReason"},"value":{"kind":"Variable","name":{"kind":"Name","value":"failureReason"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"state"}}]}}]}}]} as unknown as DocumentNode<ReportBuildJobMutation, ReportBuildJobMutationVariables>;
export const BuildUploadUrlsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"BuildUploadUrls"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"files"}},"type":{"kind":"NonNullType","type":{"kind":"ListType","type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"BuildFileInput"}}}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"buildUploadUrls"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"files"},"value":{"kind":"Variable","name":{"kind":"Name","value":"files"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"headers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"value"}}]}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}}]}}]}}]} as unknown as DocumentNode<BuildUploadUrlsMutation, BuildUploadUrlsMutationVariables>;
export const ReleasePublishingDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ReleasePublishing"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"releasePublishing"}}]}}]} as unknown as DocumentNode<ReleasePublishingQuery, ReleasePublishingQueryVariables>;
export const ReportBuildUploadedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ReportBuildUploaded"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"files"}},"type":{"kind":"NonNullType","type":{"kind":"ListType","type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"BuildFileInput"}}}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"feed"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"reportBuildUploaded"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"files"},"value":{"kind":"Variable","name":{"kind":"Name","value":"files"}}},{"kind":"Argument","name":{"kind":"Name","value":"feed"},"value":{"kind":"Variable","name":{"kind":"Name","value":"feed"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"state"}}]}}]}}]} as unknown as DocumentNode<ReportBuildUploadedMutation, ReportBuildUploadedMutationVariables>;
export const ReleasesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Releases"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"first"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"releases"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"version"}},{"kind":"Field","name":{"kind":"Name","value":"commit"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"createdBy"}},{"kind":"Field","name":{"kind":"Name","value":"jobs"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"releaseId"}},{"kind":"Field","name":{"kind":"Name","value":"target"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"failureReason"}},{"kind":"Field","name":{"kind":"Name","value":"attempts"}},{"kind":"Field","name":{"kind":"Name","value":"builderName"}},{"kind":"Field","name":{"kind":"Name","value":"stateChangedAt"}}]}}]}}]}}]}}]}}]} as unknown as DocumentNode<ReleasesQuery, ReleasesQueryVariables>;
export const NextReleaseVersionDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"NextReleaseVersion"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"nextReleaseVersion"}}]}}]} as unknown as DocumentNode<NextReleaseVersionQuery, NextReleaseVersionQueryVariables>;
export const CreateReleaseDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CreateRelease"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"version"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"commit"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"targets"}},"type":{"kind":"NonNullType","type":{"kind":"ListType","type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"BuildTarget"}}}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"createRelease"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"version"},"value":{"kind":"Variable","name":{"kind":"Name","value":"version"}}},{"kind":"Argument","name":{"kind":"Name","value":"commit"},"value":{"kind":"Variable","name":{"kind":"Name","value":"commit"}}},{"kind":"Argument","name":{"kind":"Name","value":"targets"},"value":{"kind":"Variable","name":{"kind":"Name","value":"targets"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}}]}}]} as unknown as DocumentNode<CreateReleaseMutation, CreateReleaseMutationVariables>;
export const CancelBuildJobDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CancelBuildJob"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"cancelBuildJob"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"state"}}]}}]}}]} as unknown as DocumentNode<CancelBuildJobMutation, CancelBuildJobMutationVariables>;
export const BuildJobLogDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"BuildJobLog"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"first"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"buildJobLog"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sequence"}},{"kind":"Field","name":{"kind":"Name","value":"text"}}]}}]}}]} as unknown as DocumentNode<BuildJobLogQuery, BuildJobLogQueryVariables>;
export const BuildJobUpdatedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"subscription","name":{"kind":"Name","value":"BuildJobUpdated"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"jobId"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"buildJobUpdated"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"jobId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"jobId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"job"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"releaseId"}},{"kind":"Field","name":{"kind":"Name","value":"target"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"failureReason"}},{"kind":"Field","name":{"kind":"Name","value":"attempts"}},{"kind":"Field","name":{"kind":"Name","value":"builderName"}},{"kind":"Field","name":{"kind":"Name","value":"stateChangedAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"logLines"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sequence"}},{"kind":"Field","name":{"kind":"Name","value":"text"}}]}}]}}]}}]} as unknown as DocumentNode<BuildJobUpdatedSubscription, BuildJobUpdatedSubscriptionVariables>;
export const CatalogueEntriesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CatalogueEntries"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"catalogueEntries"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"description"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"version"}},{"kind":"Field","name":{"kind":"Name","value":"author"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}},{"kind":"Field","name":{"kind":"Name","value":"documentationUrl"}},{"kind":"Field","name":{"kind":"Name","value":"marks"}},{"kind":"Field","name":{"kind":"Name","value":"networkPorts"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"protocols"}}]}},{"kind":"Field","name":{"kind":"Name","value":"class"}},{"kind":"Field","name":{"kind":"Name","value":"tier"}},{"kind":"Field","name":{"kind":"Name","value":"origin"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"publisher"}},{"kind":"Field","name":{"kind":"Name","value":"read"}}]}},{"kind":"Field","name":{"kind":"Name","value":"reviewedBy"}},{"kind":"Field","name":{"kind":"Name","value":"reviewedOn"}},{"kind":"Field","name":{"kind":"Name","value":"streams"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"protocols"}}]}},{"kind":"Field","name":{"kind":"Name","value":"optionalParts"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"on"}},{"kind":"Field","name":{"kind":"Name","value":"needsMachineSetting"}}]}},{"kind":"Field","name":{"kind":"Name","value":"lastMachineTest"}},{"kind":"Field","name":{"kind":"Name","value":"pinned"}},{"kind":"Field","name":{"kind":"Name","value":"install"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"refusal"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"needsOpenToNetwork"}}]}},{"kind":"Field","name":{"kind":"Name","value":"environmentVariables"}},{"kind":"Field","name":{"kind":"Name","value":"composeFile"}},{"kind":"Field","name":{"kind":"Name","value":"digests"}}]}}]}}]} as unknown as DocumentNode<CatalogueEntriesQuery, CatalogueEntriesQueryVariables>;
export const CatalogueInstallEntryDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CatalogueInstallEntry"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"entryId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"digest"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"installCatalogueEntry"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"entryId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"entryId"}}},{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"digest"},"value":{"kind":"Variable","name":{"kind":"Name","value":"digest"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"refusal"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"apply"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"health"}}]}}]}}]}}]} as unknown as DocumentNode<CatalogueInstallEntryMutation, CatalogueInstallEntryMutationVariables>;
export const CatalogueInstallApplyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CatalogueInstallApply"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationApply"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"health"}}]}}]}}]} as unknown as DocumentNode<CatalogueInstallApplyQuery, CatalogueInstallApplyQueryVariables>;
export const CatalogueOverrideDiscoveryDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CatalogueOverrideDiscovery"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"catalogueEntry"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"overrideSlots"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}}]}}]}}]} as unknown as DocumentNode<CatalogueOverrideDiscoveryQuery, CatalogueOverrideDiscoveryQueryVariables>;
export const CatalogueOverrideRecipeDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CatalogueOverrideRecipe"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"catalogueEntry"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"version"}},{"kind":"Field","name":{"kind":"Name","value":"hostingRevision"}},{"kind":"Field","name":{"kind":"Name","value":"overrideSlots"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"minimum"}},{"kind":"Field","name":{"kind":"Name","value":"maximum"}},{"kind":"Field","name":{"kind":"Name","value":"choices"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"label"}}]}},{"kind":"Field","name":{"kind":"Name","value":"default"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"OverrideSlotValue"}}]}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"OverrideSlotValue"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePortValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"service"}},{"kind":"Field","name":{"kind":"Name","value":"publishedPort"}},{"kind":"Field","name":{"kind":"Name","value":"containerPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"bindScope"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideBooleanValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideIntegerValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"number"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideChoiceValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"choice"}}]}}]}}]} as unknown as DocumentNode<CatalogueOverrideRecipeQuery, CatalogueOverrideRecipeQueryVariables>;
export const PreviewCatalogueOverrideDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"PreviewCatalogueOverride"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideProposalInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"catalogueOverridePlan"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ExactCatalogueOverridePlan"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"OverrideSlotValue"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePortValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"service"}},{"kind":"Field","name":{"kind":"Name","value":"publishedPort"}},{"kind":"Field","name":{"kind":"Name","value":"containerPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"bindScope"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideBooleanValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideIntegerValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"number"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideChoiceValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"choice"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ExactCatalogueOverridePlan"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePlan"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"digest"}},{"kind":"Field","name":{"kind":"Name","value":"entryId"}},{"kind":"Field","name":{"kind":"Name","value":"entryName"}},{"kind":"Field","name":{"kind":"Name","value":"entryVersion"}},{"kind":"Field","name":{"kind":"Name","value":"recipeRevision"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"imageDigests"}},{"kind":"Field","name":{"kind":"Name","value":"effective"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"slot"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"default"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"OverrideSlotValue"}}]}},{"kind":"Field","name":{"kind":"Name","value":"effective"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"OverrideSlotValue"}}]}}]}}]}}]} as unknown as DocumentNode<PreviewCatalogueOverrideQuery, PreviewCatalogueOverrideQueryVariables>;
export const PrepareCatalogueOverrideDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"PrepareCatalogueOverride"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePreparationInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"prepareCatalogueOverride"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CatalogueBrowserOverrideRequest"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"OverrideSlotValue"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePortValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"service"}},{"kind":"Field","name":{"kind":"Name","value":"publishedPort"}},{"kind":"Field","name":{"kind":"Name","value":"containerPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"bindScope"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideBooleanValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideIntegerValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"number"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideChoiceValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"choice"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ExactCatalogueOverridePlan"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePlan"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"digest"}},{"kind":"Field","name":{"kind":"Name","value":"entryId"}},{"kind":"Field","name":{"kind":"Name","value":"entryName"}},{"kind":"Field","name":{"kind":"Name","value":"entryVersion"}},{"kind":"Field","name":{"kind":"Name","value":"recipeRevision"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"imageDigests"}},{"kind":"Field","name":{"kind":"Name","value":"effective"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"slot"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"default"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"OverrideSlotValue"}}]}},{"kind":"Field","name":{"kind":"Name","value":"effective"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"OverrideSlotValue"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CatalogueBrowserOverrideRequest"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"blocker"}},{"kind":"Field","name":{"kind":"Name","value":"reviewPath"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"plan"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ExactCatalogueOverridePlan"}}]}},{"kind":"Field","name":{"kind":"Name","value":"admission"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"readAt"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"jobId"}},{"kind":"Field","name":{"kind":"Name","value":"jobState"}},{"kind":"Field","name":{"kind":"Name","value":"outcome"}},{"kind":"Field","name":{"kind":"Name","value":"health"}}]}}]} as unknown as DocumentNode<PrepareCatalogueOverrideMutation, PrepareCatalogueOverrideMutationVariables>;
export const CatalogueOverrideReviewDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CatalogueOverrideReview"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"catalogueOverrideReview"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CatalogueBrowserOverrideRequest"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"OverrideSlotValue"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePortValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"service"}},{"kind":"Field","name":{"kind":"Name","value":"publishedPort"}},{"kind":"Field","name":{"kind":"Name","value":"containerPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"bindScope"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideBooleanValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideIntegerValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"number"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideChoiceValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"choice"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ExactCatalogueOverridePlan"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePlan"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"digest"}},{"kind":"Field","name":{"kind":"Name","value":"entryId"}},{"kind":"Field","name":{"kind":"Name","value":"entryName"}},{"kind":"Field","name":{"kind":"Name","value":"entryVersion"}},{"kind":"Field","name":{"kind":"Name","value":"recipeRevision"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"imageDigests"}},{"kind":"Field","name":{"kind":"Name","value":"effective"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"slot"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"default"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"OverrideSlotValue"}}]}},{"kind":"Field","name":{"kind":"Name","value":"effective"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"OverrideSlotValue"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CatalogueBrowserOverrideRequest"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"blocker"}},{"kind":"Field","name":{"kind":"Name","value":"reviewPath"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"plan"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ExactCatalogueOverridePlan"}}]}},{"kind":"Field","name":{"kind":"Name","value":"admission"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"readAt"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"jobId"}},{"kind":"Field","name":{"kind":"Name","value":"jobState"}},{"kind":"Field","name":{"kind":"Name","value":"outcome"}},{"kind":"Field","name":{"kind":"Name","value":"health"}}]}}]} as unknown as DocumentNode<CatalogueOverrideReviewQuery, CatalogueOverrideReviewQueryVariables>;
export const CheckCatalogueOverrideDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CheckCatalogueOverride"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"revision"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"checkCatalogueOverrideAdmission"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"ObjectValue","fields":[{"kind":"ObjectField","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"ObjectField","name":{"kind":"Name","value":"revision"},"value":{"kind":"Variable","name":{"kind":"Name","value":"revision"}}}]}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CatalogueBrowserOverrideRequest"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"OverrideSlotValue"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePortValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"service"}},{"kind":"Field","name":{"kind":"Name","value":"publishedPort"}},{"kind":"Field","name":{"kind":"Name","value":"containerPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"bindScope"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideBooleanValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideIntegerValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"number"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideChoiceValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"choice"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ExactCatalogueOverridePlan"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePlan"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"digest"}},{"kind":"Field","name":{"kind":"Name","value":"entryId"}},{"kind":"Field","name":{"kind":"Name","value":"entryName"}},{"kind":"Field","name":{"kind":"Name","value":"entryVersion"}},{"kind":"Field","name":{"kind":"Name","value":"recipeRevision"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"imageDigests"}},{"kind":"Field","name":{"kind":"Name","value":"effective"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"slot"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"default"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"OverrideSlotValue"}}]}},{"kind":"Field","name":{"kind":"Name","value":"effective"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"OverrideSlotValue"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CatalogueBrowserOverrideRequest"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"blocker"}},{"kind":"Field","name":{"kind":"Name","value":"reviewPath"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"plan"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ExactCatalogueOverridePlan"}}]}},{"kind":"Field","name":{"kind":"Name","value":"admission"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"readAt"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"jobId"}},{"kind":"Field","name":{"kind":"Name","value":"jobState"}},{"kind":"Field","name":{"kind":"Name","value":"outcome"}},{"kind":"Field","name":{"kind":"Name","value":"health"}}]}}]} as unknown as DocumentNode<CheckCatalogueOverrideMutation, CheckCatalogueOverrideMutationVariables>;
export const ApproveCatalogueOverrideDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ApproveCatalogueOverride"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideApprovalInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"approveCatalogueOverride"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CatalogueBrowserOverrideRequest"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"OverrideSlotValue"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePortValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"service"}},{"kind":"Field","name":{"kind":"Name","value":"publishedPort"}},{"kind":"Field","name":{"kind":"Name","value":"containerPort"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"bindScope"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideBooleanValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideIntegerValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"number"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideChoiceValue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"choice"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ExactCatalogueOverridePlan"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverridePlan"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"digest"}},{"kind":"Field","name":{"kind":"Name","value":"entryId"}},{"kind":"Field","name":{"kind":"Name","value":"entryName"}},{"kind":"Field","name":{"kind":"Name","value":"entryVersion"}},{"kind":"Field","name":{"kind":"Name","value":"recipeRevision"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"imageDigests"}},{"kind":"Field","name":{"kind":"Name","value":"effective"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"slot"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"default"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"OverrideSlotValue"}}]}},{"kind":"Field","name":{"kind":"Name","value":"effective"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"OverrideSlotValue"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CatalogueBrowserOverrideRequest"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CatalogueOverrideRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"blocker"}},{"kind":"Field","name":{"kind":"Name","value":"reviewPath"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"plan"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ExactCatalogueOverridePlan"}}]}},{"kind":"Field","name":{"kind":"Name","value":"admission"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"readAt"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"jobId"}},{"kind":"Field","name":{"kind":"Name","value":"jobState"}},{"kind":"Field","name":{"kind":"Name","value":"outcome"}},{"kind":"Field","name":{"kind":"Name","value":"health"}}]}}]} as unknown as DocumentNode<ApproveCatalogueOverrideMutation, ApproveCatalogueOverrideMutationVariables>;
export const CataloguePlanRecipeDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CataloguePlanRecipe"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"catalogueEntry"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"hostingRevision"}},{"kind":"Field","name":{"kind":"Name","value":"digests"}},{"kind":"Field","name":{"kind":"Name","value":"environmentVariables"}},{"kind":"Field","name":{"kind":"Name","value":"composeFile"}},{"kind":"Field","name":{"kind":"Name","value":"install"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"refusal"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"needsOpenToNetwork"}}]}}]}}]}}]} as unknown as DocumentNode<CataloguePlanRecipeQuery, CataloguePlanRecipeQueryVariables>;
export const CataloguePlanMachineDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CataloguePlanMachine"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"ssh"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}},{"kind":"Field","name":{"kind":"Name","value":"hostKey"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"algorithm"}}]}}]}}]}}]}}]} as unknown as DocumentNode<CataloguePlanMachineQuery, CataloguePlanMachineQueryVariables>;
export const CataloguePlanInventoryDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CataloguePlanInventory"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containers"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"ports"}}]}}]}}]} as unknown as DocumentNode<CataloguePlanInventoryQuery, CataloguePlanInventoryQueryVariables>;
export const CataloguePlanTargetsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CataloguePlanTargets"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationApplyTargets"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}}]}}]} as unknown as DocumentNode<CataloguePlanTargetsQuery, CataloguePlanTargetsQueryVariables>;
export const HeartbeatAddedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"subscription","name":{"kind":"Name","value":"HeartbeatAdded"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"heartbeatAdded"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"NullValue"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"checkId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"heartbeat"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"responseTimeMs"}}]}}]}}]}}]} as unknown as DocumentNode<HeartbeatAddedSubscription, HeartbeatAddedSubscriptionVariables>;
export const CheckDefaultsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CheckDefaults"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"checkDefaults"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"intervalSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"retries"}},{"kind":"Field","name":{"kind":"Name","value":"retryIntervalSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"degradedThresholdMs"}}]}}]}}]} as unknown as DocumentNode<CheckDefaultsQuery, CheckDefaultsQueryVariables>;
export const SetCheckDefaultsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SetCheckDefaults"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"CheckDefaultsInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setCheckDefaults"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"intervalSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"retries"}},{"kind":"Field","name":{"kind":"Name","value":"retryIntervalSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"degradedThresholdMs"}}]}}]}}]} as unknown as DocumentNode<SetCheckDefaultsMutation, SetCheckDefaultsMutationVariables>;
export const DeviceChecksDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"DeviceChecks"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"checks"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CheckFields"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"DockerCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DockerConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"container"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"SystemdCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"SystemdConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"unit"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"SnmpCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"SnmpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"version"}},{"kind":"Field","name":{"kind":"Name","value":"oid"}},{"kind":"Field","name":{"kind":"Name","value":"expected"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"TailscalePingCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"TailscalePingConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"target"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CheckFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Check"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"parent"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}},{"kind":"Field","name":{"kind":"Name","value":"type"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"intervalSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"retries"}},{"kind":"Field","name":{"kind":"Name","value":"retryIntervalSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"degradedThresholdMs"}},{"kind":"Field","name":{"kind":"Name","value":"invert"}},{"kind":"Field","name":{"kind":"Name","value":"paused"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"certificateDaysLeft"}},{"kind":"Field","name":{"kind":"Name","value":"domainDaysLeft"}},{"kind":"Field","name":{"kind":"Name","value":"lastHeartbeat"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"responseTimeMs"}},{"kind":"Field","name":{"kind":"Name","value":"message"}}]}},{"kind":"Field","name":{"kind":"Name","value":"config"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"IcmpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}},{"kind":"Field","name":{"kind":"Name","value":"ipVersion"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"TcpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"TlsConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"serverName"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"HttpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"method"}},{"kind":"Field","name":{"kind":"Name","value":"headers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"value"}}]}},{"kind":"Field","name":{"kind":"Name","value":"body"}},{"kind":"Field","name":{"kind":"Name","value":"maxRedirects"}},{"kind":"Field","name":{"kind":"Name","value":"acceptedStatus"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"from"}},{"kind":"Field","name":{"kind":"Name","value":"to"}}]}},{"kind":"Field","name":{"kind":"Name","value":"keyword"}},{"kind":"Field","name":{"kind":"Name","value":"jsonQuery"}},{"kind":"Field","name":{"kind":"Name","value":"jsonExpected"}},{"kind":"Field","name":{"kind":"Name","value":"authKind"}},{"kind":"Field","name":{"kind":"Name","value":"verifyTls"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DnsConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"recordType"}},{"kind":"Field","name":{"kind":"Name","value":"resolver"}},{"kind":"Field","name":{"kind":"Name","value":"expected"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"PushConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pushPath"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"GroupConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"children"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DomainExpiryConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"domain"}},{"kind":"Field","name":{"kind":"Name","value":"warnDays"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"DockerCheckConfig"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"SystemdCheckConfig"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"SnmpCheckConfig"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"TailscalePingCheckConfig"}}]}}]}}]} as unknown as DocumentNode<DeviceChecksQuery, DeviceChecksQueryVariables>;
export const CheckHeartbeatsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CheckHeartbeats"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"first"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"check"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"heartbeats"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}},{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"responseTimeMs"}},{"kind":"Field","name":{"kind":"Name","value":"message"}}]}}]}}]}}]}}]}}]} as unknown as DocumentNode<CheckHeartbeatsQuery, CheckHeartbeatsQueryVariables>;
export const CreateCheckDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CreateCheck"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"CreateCheckInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"createCheck"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CheckFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"DockerCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DockerConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"container"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"SystemdCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"SystemdConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"unit"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"SnmpCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"SnmpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"version"}},{"kind":"Field","name":{"kind":"Name","value":"oid"}},{"kind":"Field","name":{"kind":"Name","value":"expected"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"TailscalePingCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"TailscalePingConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"target"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CheckFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Check"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"parent"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}},{"kind":"Field","name":{"kind":"Name","value":"type"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"intervalSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"retries"}},{"kind":"Field","name":{"kind":"Name","value":"retryIntervalSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"degradedThresholdMs"}},{"kind":"Field","name":{"kind":"Name","value":"invert"}},{"kind":"Field","name":{"kind":"Name","value":"paused"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"certificateDaysLeft"}},{"kind":"Field","name":{"kind":"Name","value":"domainDaysLeft"}},{"kind":"Field","name":{"kind":"Name","value":"lastHeartbeat"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"responseTimeMs"}},{"kind":"Field","name":{"kind":"Name","value":"message"}}]}},{"kind":"Field","name":{"kind":"Name","value":"config"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"IcmpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}},{"kind":"Field","name":{"kind":"Name","value":"ipVersion"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"TcpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"TlsConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"serverName"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"HttpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"method"}},{"kind":"Field","name":{"kind":"Name","value":"headers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"value"}}]}},{"kind":"Field","name":{"kind":"Name","value":"body"}},{"kind":"Field","name":{"kind":"Name","value":"maxRedirects"}},{"kind":"Field","name":{"kind":"Name","value":"acceptedStatus"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"from"}},{"kind":"Field","name":{"kind":"Name","value":"to"}}]}},{"kind":"Field","name":{"kind":"Name","value":"keyword"}},{"kind":"Field","name":{"kind":"Name","value":"jsonQuery"}},{"kind":"Field","name":{"kind":"Name","value":"jsonExpected"}},{"kind":"Field","name":{"kind":"Name","value":"authKind"}},{"kind":"Field","name":{"kind":"Name","value":"verifyTls"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DnsConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"recordType"}},{"kind":"Field","name":{"kind":"Name","value":"resolver"}},{"kind":"Field","name":{"kind":"Name","value":"expected"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"PushConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pushPath"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"GroupConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"children"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DomainExpiryConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"domain"}},{"kind":"Field","name":{"kind":"Name","value":"warnDays"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"DockerCheckConfig"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"SystemdCheckConfig"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"SnmpCheckConfig"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"TailscalePingCheckConfig"}}]}}]}}]} as unknown as DocumentNode<CreateCheckMutation, CreateCheckMutationVariables>;
export const UpdateCheckDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"UpdateCheck"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"UpdateCheckInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"updateCheck"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CheckFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"DockerCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DockerConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"container"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"SystemdCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"SystemdConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"unit"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"SnmpCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"SnmpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"version"}},{"kind":"Field","name":{"kind":"Name","value":"oid"}},{"kind":"Field","name":{"kind":"Name","value":"expected"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"TailscalePingCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"TailscalePingConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"target"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CheckFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Check"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"parent"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}},{"kind":"Field","name":{"kind":"Name","value":"type"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"intervalSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"retries"}},{"kind":"Field","name":{"kind":"Name","value":"retryIntervalSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"degradedThresholdMs"}},{"kind":"Field","name":{"kind":"Name","value":"invert"}},{"kind":"Field","name":{"kind":"Name","value":"paused"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"certificateDaysLeft"}},{"kind":"Field","name":{"kind":"Name","value":"domainDaysLeft"}},{"kind":"Field","name":{"kind":"Name","value":"lastHeartbeat"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"responseTimeMs"}},{"kind":"Field","name":{"kind":"Name","value":"message"}}]}},{"kind":"Field","name":{"kind":"Name","value":"config"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"IcmpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}},{"kind":"Field","name":{"kind":"Name","value":"ipVersion"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"TcpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"TlsConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"serverName"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"HttpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"method"}},{"kind":"Field","name":{"kind":"Name","value":"headers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"value"}}]}},{"kind":"Field","name":{"kind":"Name","value":"body"}},{"kind":"Field","name":{"kind":"Name","value":"maxRedirects"}},{"kind":"Field","name":{"kind":"Name","value":"acceptedStatus"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"from"}},{"kind":"Field","name":{"kind":"Name","value":"to"}}]}},{"kind":"Field","name":{"kind":"Name","value":"keyword"}},{"kind":"Field","name":{"kind":"Name","value":"jsonQuery"}},{"kind":"Field","name":{"kind":"Name","value":"jsonExpected"}},{"kind":"Field","name":{"kind":"Name","value":"authKind"}},{"kind":"Field","name":{"kind":"Name","value":"verifyTls"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DnsConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"recordType"}},{"kind":"Field","name":{"kind":"Name","value":"resolver"}},{"kind":"Field","name":{"kind":"Name","value":"expected"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"PushConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pushPath"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"GroupConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"children"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DomainExpiryConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"domain"}},{"kind":"Field","name":{"kind":"Name","value":"warnDays"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"DockerCheckConfig"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"SystemdCheckConfig"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"SnmpCheckConfig"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"TailscalePingCheckConfig"}}]}}]}}]} as unknown as DocumentNode<UpdateCheckMutation, UpdateCheckMutationVariables>;
export const DeleteCheckDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"DeleteCheck"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deleteCheck"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}]}]}}]} as unknown as DocumentNode<DeleteCheckMutation, DeleteCheckMutationVariables>;
export const SetCheckPausedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SetCheckPaused"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"paused"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setCheckPaused"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"paused"},"value":{"kind":"Variable","name":{"kind":"Name","value":"paused"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CheckFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"DockerCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DockerConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"container"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"SystemdCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"SystemdConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"unit"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"SnmpCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"SnmpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"version"}},{"kind":"Field","name":{"kind":"Name","value":"oid"}},{"kind":"Field","name":{"kind":"Name","value":"expected"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"TailscalePingCheckConfig"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"TailscalePingConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"Field","name":{"kind":"Name","value":"target"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CheckFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Check"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"parent"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}},{"kind":"Field","name":{"kind":"Name","value":"type"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"intervalSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"retries"}},{"kind":"Field","name":{"kind":"Name","value":"retryIntervalSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"degradedThresholdMs"}},{"kind":"Field","name":{"kind":"Name","value":"invert"}},{"kind":"Field","name":{"kind":"Name","value":"paused"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"certificateDaysLeft"}},{"kind":"Field","name":{"kind":"Name","value":"domainDaysLeft"}},{"kind":"Field","name":{"kind":"Name","value":"lastHeartbeat"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"responseTimeMs"}},{"kind":"Field","name":{"kind":"Name","value":"message"}}]}},{"kind":"Field","name":{"kind":"Name","value":"config"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"IcmpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}},{"kind":"Field","name":{"kind":"Name","value":"ipVersion"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"TcpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"TlsConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"serverName"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"HttpConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"method"}},{"kind":"Field","name":{"kind":"Name","value":"headers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"value"}}]}},{"kind":"Field","name":{"kind":"Name","value":"body"}},{"kind":"Field","name":{"kind":"Name","value":"maxRedirects"}},{"kind":"Field","name":{"kind":"Name","value":"acceptedStatus"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"from"}},{"kind":"Field","name":{"kind":"Name","value":"to"}}]}},{"kind":"Field","name":{"kind":"Name","value":"keyword"}},{"kind":"Field","name":{"kind":"Name","value":"jsonQuery"}},{"kind":"Field","name":{"kind":"Name","value":"jsonExpected"}},{"kind":"Field","name":{"kind":"Name","value":"authKind"}},{"kind":"Field","name":{"kind":"Name","value":"verifyTls"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DnsConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"recordType"}},{"kind":"Field","name":{"kind":"Name","value":"resolver"}},{"kind":"Field","name":{"kind":"Name","value":"expected"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"PushConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pushPath"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"GroupConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"children"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DomainExpiryConfig"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"domain"}},{"kind":"Field","name":{"kind":"Name","value":"warnDays"}},{"kind":"Field","name":{"kind":"Name","value":"timeoutMs"}}]}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"DockerCheckConfig"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"SystemdCheckConfig"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"SnmpCheckConfig"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"TailscalePingCheckConfig"}}]}}]}}]} as unknown as DocumentNode<SetCheckPausedMutation, SetCheckPausedMutationVariables>;
export const CheckNotificationsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CheckNotifications"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"check"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"notifications"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"channels"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}},{"kind":"Field","name":{"kind":"Name","value":"resendEveryBeats"}}]}}]}}]}}]} as unknown as DocumentNode<CheckNotificationsQuery, CheckNotificationsQueryVariables>;
export const SetCheckNotificationsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SetCheckNotifications"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"checkId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"CheckNotificationsInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setCheckNotifications"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"checkId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"checkId"}}},{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"channels"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}},{"kind":"Field","name":{"kind":"Name","value":"resendEveryBeats"}}]}}]}}]} as unknown as DocumentNode<SetCheckNotificationsMutation, SetCheckNotificationsMutationVariables>;
export const CodeBotsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeBots"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"bots"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CodeBotFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"devices"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"200"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CodeBotFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Bot"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"handle"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"projectId"}},{"kind":"Field","name":{"kind":"Name","value":"repositoryId"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}},{"kind":"Field","name":{"kind":"Name","value":"instructions"}},{"kind":"Field","name":{"kind":"Name","value":"schedule"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"time"}},{"kind":"Field","name":{"kind":"Name","value":"days"}},{"kind":"Field","name":{"kind":"Name","value":"everyHours"}},{"kind":"Field","name":{"kind":"Name","value":"timeZone"}}]}},{"kind":"Field","name":{"kind":"Name","value":"events"}},{"kind":"Field","name":{"kind":"Name","value":"askers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"account"}},{"kind":"Field","name":{"kind":"Name","value":"login"}}]}},{"kind":"Field","name":{"kind":"Name","value":"workers"}},{"kind":"Field","name":{"kind":"Name","value":"workerCaution"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"reasonUntil"}},{"kind":"Field","name":{"kind":"Name","value":"nextAt"}},{"kind":"Field","name":{"kind":"Name","value":"upcoming"}},{"kind":"Field","name":{"kind":"Name","value":"activeRun"}},{"kind":"Field","name":{"kind":"Name","value":"activeWorkers"}},{"kind":"Field","name":{"kind":"Name","value":"skippedWhilePaused"}},{"kind":"Field","name":{"kind":"Name","value":"terms"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"hubLoadWarning"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"changedAt"}}]}}]} as unknown as DocumentNode<CodeBotsQuery, CodeBotsQueryVariables>;
export const CodeBotTriggersDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeBotTriggers"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"bot"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"botTriggers"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"bot"},"value":{"kind":"Variable","name":{"kind":"Name","value":"bot"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"100"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CodeBotTriggerFields"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CodeBotTriggerFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"BotTrigger"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"bot"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"reference"}},{"kind":"Field","name":{"kind":"Name","value":"repositoryId"}},{"kind":"Field","name":{"kind":"Name","value":"author"}},{"kind":"Field","name":{"kind":"Name","value":"authorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"outcome"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"thread"}}]}}]} as unknown as DocumentNode<CodeBotTriggersQuery, CodeBotTriggersQueryVariables>;
export const CodeHubRunnerDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeHubRunner"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hubRunner"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"version"}},{"kind":"Field","name":{"kind":"Name","value":"slots"}},{"kind":"Field","name":{"kind":"Name","value":"activeRuns"}},{"kind":"Field","name":{"kind":"Name","value":"programs"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"version"}},{"kind":"Field","name":{"kind":"Name","value":"installed"}}]}},{"kind":"Field","name":{"kind":"Name","value":"memoryMib"}},{"kind":"Field","name":{"kind":"Name","value":"processors"}},{"kind":"Field","name":{"kind":"Name","value":"seenAt"}},{"kind":"Field","name":{"kind":"Name","value":"egress"}}]}}]}}]} as unknown as DocumentNode<CodeHubRunnerQuery, CodeHubRunnerQueryVariables>;
export const CodeHubSignInsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeHubSignIns"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hubAgentSignIns"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"copiedAt"}}]}}]}}]} as unknown as DocumentNode<CodeHubSignInsQuery, CodeHubSignInsQueryVariables>;
export const CodeSignInSourcesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeSignInSources"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"program"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadLaunchProgram"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"agentSignInSources"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"program"},"value":{"kind":"Variable","name":{"kind":"Name","value":"program"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"copy"}},{"kind":"Field","name":{"kind":"Name","value":"reportedAt"}}]}}]}}]} as unknown as DocumentNode<CodeSignInSourcesQuery, CodeSignInSourcesQueryVariables>;
export const CodeBotChoicesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeBotChoices"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"projects"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"100"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"group"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"fullName"}},{"kind":"Field","name":{"kind":"Name","value":"archived"}},{"kind":"Field","name":{"kind":"Name","value":"gone"}}]}}]}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"devices"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"200"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"status"}}]}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"agentThreadStartTargets"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"}},{"kind":"Field","name":{"kind":"Name","value":"project"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}}]}}]}}]} as unknown as DocumentNode<CodeBotChoicesQuery, CodeBotChoicesQueryVariables>;
export const CodeBotImportPreviewDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeBotImportPreview"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"BotImportInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"botImportPreview"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"drafts"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"origin"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"instructions"}},{"kind":"Field","name":{"kind":"Name","value":"schedule"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"time"}},{"kind":"Field","name":{"kind":"Name","value":"days"}},{"kind":"Field","name":{"kind":"Name","value":"everyHours"}},{"kind":"Field","name":{"kind":"Name","value":"timeZone"}}]}},{"kind":"Field","name":{"kind":"Name","value":"events"}},{"kind":"Field","name":{"kind":"Name","value":"leftOut"}}]}},{"kind":"Field","name":{"kind":"Name","value":"skipped"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"origin"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}}]}}]}}]}}]} as unknown as DocumentNode<CodeBotImportPreviewQuery, CodeBotImportPreviewQueryVariables>;
export const CodeBotExportDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeBotExport"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"botExport"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}]}]}}]} as unknown as DocumentNode<CodeBotExportQuery, CodeBotExportQueryVariables>;
export const CodeBotMakeDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeBotMake"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"BotInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"makeBot"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CodeBotFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CodeBotFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Bot"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"handle"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"projectId"}},{"kind":"Field","name":{"kind":"Name","value":"repositoryId"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}},{"kind":"Field","name":{"kind":"Name","value":"instructions"}},{"kind":"Field","name":{"kind":"Name","value":"schedule"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"time"}},{"kind":"Field","name":{"kind":"Name","value":"days"}},{"kind":"Field","name":{"kind":"Name","value":"everyHours"}},{"kind":"Field","name":{"kind":"Name","value":"timeZone"}}]}},{"kind":"Field","name":{"kind":"Name","value":"events"}},{"kind":"Field","name":{"kind":"Name","value":"askers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"account"}},{"kind":"Field","name":{"kind":"Name","value":"login"}}]}},{"kind":"Field","name":{"kind":"Name","value":"workers"}},{"kind":"Field","name":{"kind":"Name","value":"workerCaution"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"reasonUntil"}},{"kind":"Field","name":{"kind":"Name","value":"nextAt"}},{"kind":"Field","name":{"kind":"Name","value":"upcoming"}},{"kind":"Field","name":{"kind":"Name","value":"activeRun"}},{"kind":"Field","name":{"kind":"Name","value":"activeWorkers"}},{"kind":"Field","name":{"kind":"Name","value":"skippedWhilePaused"}},{"kind":"Field","name":{"kind":"Name","value":"terms"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"hubLoadWarning"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"changedAt"}}]}}]} as unknown as DocumentNode<CodeBotMakeMutation, CodeBotMakeMutationVariables>;
export const CodeBotChangeDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeBotChange"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"revision"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"BotInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"changeBot"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"revision"},"value":{"kind":"Variable","name":{"kind":"Name","value":"revision"}}},{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CodeBotFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CodeBotFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Bot"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"handle"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"projectId"}},{"kind":"Field","name":{"kind":"Name","value":"repositoryId"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}},{"kind":"Field","name":{"kind":"Name","value":"instructions"}},{"kind":"Field","name":{"kind":"Name","value":"schedule"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"time"}},{"kind":"Field","name":{"kind":"Name","value":"days"}},{"kind":"Field","name":{"kind":"Name","value":"everyHours"}},{"kind":"Field","name":{"kind":"Name","value":"timeZone"}}]}},{"kind":"Field","name":{"kind":"Name","value":"events"}},{"kind":"Field","name":{"kind":"Name","value":"askers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"account"}},{"kind":"Field","name":{"kind":"Name","value":"login"}}]}},{"kind":"Field","name":{"kind":"Name","value":"workers"}},{"kind":"Field","name":{"kind":"Name","value":"workerCaution"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"reasonUntil"}},{"kind":"Field","name":{"kind":"Name","value":"nextAt"}},{"kind":"Field","name":{"kind":"Name","value":"upcoming"}},{"kind":"Field","name":{"kind":"Name","value":"activeRun"}},{"kind":"Field","name":{"kind":"Name","value":"activeWorkers"}},{"kind":"Field","name":{"kind":"Name","value":"skippedWhilePaused"}},{"kind":"Field","name":{"kind":"Name","value":"terms"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"hubLoadWarning"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"changedAt"}}]}}]} as unknown as DocumentNode<CodeBotChangeMutation, CodeBotChangeMutationVariables>;
export const CodeBotConfirmDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeBotConfirm"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"revision"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"hubLoad"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"confirmBotTerms"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"revision"},"value":{"kind":"Variable","name":{"kind":"Name","value":"revision"}}},{"kind":"Argument","name":{"kind":"Name","value":"hubLoad"},"value":{"kind":"Variable","name":{"kind":"Name","value":"hubLoad"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CodeBotFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CodeBotFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Bot"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"handle"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"projectId"}},{"kind":"Field","name":{"kind":"Name","value":"repositoryId"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}},{"kind":"Field","name":{"kind":"Name","value":"instructions"}},{"kind":"Field","name":{"kind":"Name","value":"schedule"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"time"}},{"kind":"Field","name":{"kind":"Name","value":"days"}},{"kind":"Field","name":{"kind":"Name","value":"everyHours"}},{"kind":"Field","name":{"kind":"Name","value":"timeZone"}}]}},{"kind":"Field","name":{"kind":"Name","value":"events"}},{"kind":"Field","name":{"kind":"Name","value":"askers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"account"}},{"kind":"Field","name":{"kind":"Name","value":"login"}}]}},{"kind":"Field","name":{"kind":"Name","value":"workers"}},{"kind":"Field","name":{"kind":"Name","value":"workerCaution"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"reasonUntil"}},{"kind":"Field","name":{"kind":"Name","value":"nextAt"}},{"kind":"Field","name":{"kind":"Name","value":"upcoming"}},{"kind":"Field","name":{"kind":"Name","value":"activeRun"}},{"kind":"Field","name":{"kind":"Name","value":"activeWorkers"}},{"kind":"Field","name":{"kind":"Name","value":"skippedWhilePaused"}},{"kind":"Field","name":{"kind":"Name","value":"terms"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"hubLoadWarning"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"changedAt"}}]}}]} as unknown as DocumentNode<CodeBotConfirmMutation, CodeBotConfirmMutationVariables>;
export const CodeBotPauseDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeBotPause"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pauseBot"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CodeBotFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CodeBotFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Bot"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"handle"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"projectId"}},{"kind":"Field","name":{"kind":"Name","value":"repositoryId"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}},{"kind":"Field","name":{"kind":"Name","value":"instructions"}},{"kind":"Field","name":{"kind":"Name","value":"schedule"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"time"}},{"kind":"Field","name":{"kind":"Name","value":"days"}},{"kind":"Field","name":{"kind":"Name","value":"everyHours"}},{"kind":"Field","name":{"kind":"Name","value":"timeZone"}}]}},{"kind":"Field","name":{"kind":"Name","value":"events"}},{"kind":"Field","name":{"kind":"Name","value":"askers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"account"}},{"kind":"Field","name":{"kind":"Name","value":"login"}}]}},{"kind":"Field","name":{"kind":"Name","value":"workers"}},{"kind":"Field","name":{"kind":"Name","value":"workerCaution"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"reasonUntil"}},{"kind":"Field","name":{"kind":"Name","value":"nextAt"}},{"kind":"Field","name":{"kind":"Name","value":"upcoming"}},{"kind":"Field","name":{"kind":"Name","value":"activeRun"}},{"kind":"Field","name":{"kind":"Name","value":"activeWorkers"}},{"kind":"Field","name":{"kind":"Name","value":"skippedWhilePaused"}},{"kind":"Field","name":{"kind":"Name","value":"terms"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"hubLoadWarning"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"changedAt"}}]}}]} as unknown as DocumentNode<CodeBotPauseMutation, CodeBotPauseMutationVariables>;
export const CodeBotResumeDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeBotResume"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"resumeBot"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CodeBotFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CodeBotFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Bot"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"handle"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"projectId"}},{"kind":"Field","name":{"kind":"Name","value":"repositoryId"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}},{"kind":"Field","name":{"kind":"Name","value":"instructions"}},{"kind":"Field","name":{"kind":"Name","value":"schedule"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"time"}},{"kind":"Field","name":{"kind":"Name","value":"days"}},{"kind":"Field","name":{"kind":"Name","value":"everyHours"}},{"kind":"Field","name":{"kind":"Name","value":"timeZone"}}]}},{"kind":"Field","name":{"kind":"Name","value":"events"}},{"kind":"Field","name":{"kind":"Name","value":"askers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"account"}},{"kind":"Field","name":{"kind":"Name","value":"login"}}]}},{"kind":"Field","name":{"kind":"Name","value":"workers"}},{"kind":"Field","name":{"kind":"Name","value":"workerCaution"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"reasonUntil"}},{"kind":"Field","name":{"kind":"Name","value":"nextAt"}},{"kind":"Field","name":{"kind":"Name","value":"upcoming"}},{"kind":"Field","name":{"kind":"Name","value":"activeRun"}},{"kind":"Field","name":{"kind":"Name","value":"activeWorkers"}},{"kind":"Field","name":{"kind":"Name","value":"skippedWhilePaused"}},{"kind":"Field","name":{"kind":"Name","value":"terms"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"hubLoadWarning"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"changedAt"}}]}}]} as unknown as DocumentNode<CodeBotResumeMutation, CodeBotResumeMutationVariables>;
export const CodeBotStopDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeBotStop"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"stopBot"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CodeBotFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CodeBotFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Bot"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"handle"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"projectId"}},{"kind":"Field","name":{"kind":"Name","value":"repositoryId"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}},{"kind":"Field","name":{"kind":"Name","value":"instructions"}},{"kind":"Field","name":{"kind":"Name","value":"schedule"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"time"}},{"kind":"Field","name":{"kind":"Name","value":"days"}},{"kind":"Field","name":{"kind":"Name","value":"everyHours"}},{"kind":"Field","name":{"kind":"Name","value":"timeZone"}}]}},{"kind":"Field","name":{"kind":"Name","value":"events"}},{"kind":"Field","name":{"kind":"Name","value":"askers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"account"}},{"kind":"Field","name":{"kind":"Name","value":"login"}}]}},{"kind":"Field","name":{"kind":"Name","value":"workers"}},{"kind":"Field","name":{"kind":"Name","value":"workerCaution"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"reasonUntil"}},{"kind":"Field","name":{"kind":"Name","value":"nextAt"}},{"kind":"Field","name":{"kind":"Name","value":"upcoming"}},{"kind":"Field","name":{"kind":"Name","value":"activeRun"}},{"kind":"Field","name":{"kind":"Name","value":"activeWorkers"}},{"kind":"Field","name":{"kind":"Name","value":"skippedWhilePaused"}},{"kind":"Field","name":{"kind":"Name","value":"terms"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"hubLoadWarning"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"changedAt"}}]}}]} as unknown as DocumentNode<CodeBotStopMutation, CodeBotStopMutationVariables>;
export const CodeBotDeleteDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeBotDelete"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"confirm"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deleteBot"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"confirm"},"value":{"kind":"Variable","name":{"kind":"Name","value":"confirm"}}}]}]}}]} as unknown as DocumentNode<CodeBotDeleteMutation, CodeBotDeleteMutationVariables>;
export const CodeBotAskersDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeBotAskers"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"revision"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"accounts"}},"type":{"kind":"NonNullType","type":{"kind":"ListType","type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setBotAskers"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"revision"},"value":{"kind":"Variable","name":{"kind":"Name","value":"revision"}}},{"kind":"Argument","name":{"kind":"Name","value":"accounts"},"value":{"kind":"Variable","name":{"kind":"Name","value":"accounts"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CodeBotFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CodeBotFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Bot"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"handle"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"projectId"}},{"kind":"Field","name":{"kind":"Name","value":"repositoryId"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}},{"kind":"Field","name":{"kind":"Name","value":"instructions"}},{"kind":"Field","name":{"kind":"Name","value":"schedule"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"time"}},{"kind":"Field","name":{"kind":"Name","value":"days"}},{"kind":"Field","name":{"kind":"Name","value":"everyHours"}},{"kind":"Field","name":{"kind":"Name","value":"timeZone"}}]}},{"kind":"Field","name":{"kind":"Name","value":"events"}},{"kind":"Field","name":{"kind":"Name","value":"askers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"account"}},{"kind":"Field","name":{"kind":"Name","value":"login"}}]}},{"kind":"Field","name":{"kind":"Name","value":"workers"}},{"kind":"Field","name":{"kind":"Name","value":"workerCaution"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"reasonUntil"}},{"kind":"Field","name":{"kind":"Name","value":"nextAt"}},{"kind":"Field","name":{"kind":"Name","value":"upcoming"}},{"kind":"Field","name":{"kind":"Name","value":"activeRun"}},{"kind":"Field","name":{"kind":"Name","value":"activeWorkers"}},{"kind":"Field","name":{"kind":"Name","value":"skippedWhilePaused"}},{"kind":"Field","name":{"kind":"Name","value":"terms"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"anyDevice"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"hubLoadWarning"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"changedAt"}}]}}]} as unknown as DocumentNode<CodeBotAskersMutation, CodeBotAskersMutationVariables>;
export const CodeHubSignInCopyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeHubSignInCopy"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"program"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadLaunchProgram"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"device"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"copyAgentSignInToHub"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"program"},"value":{"kind":"Variable","name":{"kind":"Name","value":"program"}}},{"kind":"Argument","name":{"kind":"Name","value":"device"},"value":{"kind":"Variable","name":{"kind":"Name","value":"device"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"copiedAt"}}]}}]}}]} as unknown as DocumentNode<CodeHubSignInCopyMutation, CodeHubSignInCopyMutationVariables>;
export const CodeHubSignInRemoveDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeHubSignInRemove"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"program"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadLaunchProgram"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"removeHubAgentSignIn"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"program"},"value":{"kind":"Variable","name":{"kind":"Name","value":"program"}}}]}]}}]} as unknown as DocumentNode<CodeHubSignInRemoveMutation, CodeHubSignInRemoveMutationVariables>;
export const CodeLimitsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeLimits"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"agentUsage"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"by"},"value":{"kind":"ListValue","values":[]}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"accounts"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"key"}},{"kind":"Field","name":{"kind":"Name","value":"shortKey"}},{"kind":"Field","name":{"kind":"Name","value":"source"}},{"kind":"Field","name":{"kind":"Name","value":"profile"}},{"kind":"Field","name":{"kind":"Name","value":"plan"}},{"kind":"Field","name":{"kind":"Name","value":"reportedAt"}},{"kind":"Field","name":{"kind":"Name","value":"devices"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"limits"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"window"}},{"kind":"Field","name":{"kind":"Name","value":"usedPercent"}},{"kind":"Field","name":{"kind":"Name","value":"resetsAt"}},{"kind":"Field","name":{"kind":"Name","value":"reached"}}]}}]}}]}}]}}]} as unknown as DocumentNode<CodeLimitsQuery, CodeLimitsQueryVariables>;
export const MobileThreadInboxDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"MobileThreadInbox"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"agentThreads"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"MobileThreadSummary"}}]}},{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"MobileThreadSummary"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadSummary"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"onHub"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"activityAt"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"question"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"request"}},{"kind":"Field","name":{"kind":"Name","value":"text"}},{"kind":"Field","name":{"kind":"Name","value":"choices"}}]}}]}}]} as unknown as DocumentNode<MobileThreadInboxQuery, MobileThreadInboxQueryVariables>;
export const MobileThreadSnapshotDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"MobileThreadSnapshot"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"agentThread"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"summary"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"MobileThreadSummary"}}]}},{"kind":"Field","name":{"kind":"Name","value":"entries"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sequence"}},{"kind":"Field","name":{"kind":"Name","value":"content"}}]}},{"kind":"Field","name":{"kind":"Name","value":"lastSequence"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"MobileThreadSummary"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadSummary"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"onHub"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"activityAt"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"question"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"request"}},{"kind":"Field","name":{"kind":"Name","value":"text"}},{"kind":"Field","name":{"kind":"Name","value":"choices"}}]}}]}}]} as unknown as DocumentNode<MobileThreadSnapshotQuery, MobileThreadSnapshotQueryVariables>;
export const MobileThreadSummaryRefreshDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"MobileThreadSummaryRefresh"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"agentThread"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"summary"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"MobileThreadSummary"}}]}},{"kind":"Field","name":{"kind":"Name","value":"lastSequence"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"MobileThreadSummary"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadSummary"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"onHub"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"activityAt"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"question"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"request"}},{"kind":"Field","name":{"kind":"Name","value":"text"}},{"kind":"Field","name":{"kind":"Name","value":"choices"}}]}}]}}]} as unknown as DocumentNode<MobileThreadSummaryRefreshQuery, MobileThreadSummaryRefreshQueryVariables>;
export const MobileThreadEntriesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"subscription","name":{"kind":"Name","value":"MobileThreadEntries"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"afterSequence"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"agentThreadEntries"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"afterSequence"},"value":{"kind":"Variable","name":{"kind":"Name","value":"afterSequence"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sequence"}},{"kind":"Field","name":{"kind":"Name","value":"content"}}]}}]}}]} as unknown as DocumentNode<MobileThreadEntriesSubscription, MobileThreadEntriesSubscriptionVariables>;
export const MobileRemoteOperatorDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"MobileRemoteOperator"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"me"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}}]}}]} as unknown as DocumentNode<MobileRemoteOperatorQuery, MobileRemoteOperatorQueryVariables>;
export const MobileHubStartDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"MobileHubStart"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"AgentSessionStartInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"startAgentSession"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"MobileLaunchReceipt"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"MobileLaunchReceipt"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadLaunchReceipt"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"launch"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"cause"}},{"kind":"Field","name":{"kind":"Name","value":"thread"}},{"kind":"Field","name":{"kind":"Name","value":"binding"}},{"kind":"Field","name":{"kind":"Name","value":"firstCommand"}}]}}]} as unknown as DocumentNode<MobileHubStartMutation, MobileHubStartMutationVariables>;
export const MobileRemoteTargetsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"MobileRemoteTargets"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"agentThreadStartTargets"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"}},{"kind":"Field","name":{"kind":"Name","value":"project"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}}]}}]}}]} as unknown as DocumentNode<MobileRemoteTargetsQuery, MobileRemoteTargetsQueryVariables>;
export const MobileRemoteLaunchDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"MobileRemoteLaunch"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"launch"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"agentThreadLaunch"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"launch"},"value":{"kind":"Variable","name":{"kind":"Name","value":"launch"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"MobileLaunchReceipt"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"MobileLaunchReceipt"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadLaunchReceipt"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"launch"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"cause"}},{"kind":"Field","name":{"kind":"Name","value":"thread"}},{"kind":"Field","name":{"kind":"Name","value":"binding"}},{"kind":"Field","name":{"kind":"Name","value":"firstCommand"}}]}}]} as unknown as DocumentNode<MobileRemoteLaunchQuery, MobileRemoteLaunchQueryVariables>;
export const MobileRemoteCommandDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"MobileRemoteCommand"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"command"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"agentThreadCommand"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"command"},"value":{"kind":"Variable","name":{"kind":"Name","value":"command"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"MobileCommandReceipt"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"MobileCommandReceipt"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadCommandReceipt"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"command"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"cause"}}]}}]} as unknown as DocumentNode<MobileRemoteCommandQuery, MobileRemoteCommandQueryVariables>;
export const MobileRemoteControlDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"MobileRemoteControl"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"thread"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"agentThreadControl"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"thread"},"value":{"kind":"Variable","name":{"kind":"Name","value":"thread"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"thread"}},{"kind":"Field","name":{"kind":"Name","value":"offer"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"process"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"actions"}},{"kind":"Field","name":{"kind":"Name","value":"stopTargets"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"process"}},{"kind":"Field","name":{"kind":"Name","value":"turn"}}]}},{"kind":"Field","name":{"kind":"Name","value":"requests"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"subject"}},{"kind":"Field","name":{"kind":"Name","value":"details"}},{"kind":"Field","name":{"kind":"Name","value":"decisions"}},{"kind":"Field","name":{"kind":"Name","value":"rules"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"selector"}},{"kind":"Field","name":{"kind":"Name","value":"label"}}]}},{"kind":"Field","name":{"kind":"Name","value":"questions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"key"}},{"kind":"Field","name":{"kind":"Name","value":"text"}},{"kind":"Field","name":{"kind":"Name","value":"choices"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"label"}}]}},{"kind":"Field","name":{"kind":"Name","value":"many"}},{"kind":"Field","name":{"kind":"Name","value":"freeText"}}]}}]}}]}}]}}]}}]} as unknown as DocumentNode<MobileRemoteControlQuery, MobileRemoteControlQueryVariables>;
export const MobileRemoteStartDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"MobileRemoteStart"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadStartInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"startAgentThread"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"MobileLaunchReceipt"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"MobileLaunchReceipt"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadLaunchReceipt"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"launch"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"cause"}},{"kind":"Field","name":{"kind":"Name","value":"thread"}},{"kind":"Field","name":{"kind":"Name","value":"binding"}},{"kind":"Field","name":{"kind":"Name","value":"firstCommand"}}]}}]} as unknown as DocumentNode<MobileRemoteStartMutation, MobileRemoteStartMutationVariables>;
export const MobileRemotePromptDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"MobileRemotePrompt"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadPromptInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sendAgentThreadPrompt"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"MobileCommandReceipt"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"MobileCommandReceipt"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadCommandReceipt"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"command"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"cause"}}]}}]} as unknown as DocumentNode<MobileRemotePromptMutation, MobileRemotePromptMutationVariables>;
export const MobileRemoteAnswerDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"MobileRemoteAnswer"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadAnswerInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"answerAgentThreadRequest"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"MobileCommandReceipt"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"MobileCommandReceipt"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadCommandReceipt"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"command"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"cause"}}]}}]} as unknown as DocumentNode<MobileRemoteAnswerMutation, MobileRemoteAnswerMutationVariables>;
export const MobileRemoteStopDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"MobileRemoteStop"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadStopInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"stopAgentThread"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"MobileCommandReceipt"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"MobileCommandReceipt"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentThreadCommandReceipt"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"command"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"cause"}}]}}]} as unknown as DocumentNode<MobileRemoteStopMutation, MobileRemoteStopMutationVariables>;
export const CodeNodesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeNodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"devices"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"200"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"status"}}]}}]}}]}}]}}]} as unknown as DocumentNode<CodeNodesQuery, CodeNodesQueryVariables>;
export const CodeNodeWorkspacesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeNodeWorkspaces"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"device"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"managedCodeWorkspaces"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"device"},"value":{"kind":"Variable","name":{"kind":"Name","value":"device"}}}]}]}}]} as unknown as DocumentNode<CodeNodeWorkspacesQuery, CodeNodeWorkspacesQueryVariables>;
export const CodeNodeEnableDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeNodeEnable"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"device"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"workspace"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"enabled"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setManagedCodeWorkspaceEnabled"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"device"},"value":{"kind":"Variable","name":{"kind":"Name","value":"device"}}},{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"ObjectValue","fields":[{"kind":"ObjectField","name":{"kind":"Name","value":"workspace"},"value":{"kind":"Variable","name":{"kind":"Name","value":"workspace"}}},{"kind":"ObjectField","name":{"kind":"Name","value":"enabled"},"value":{"kind":"Variable","name":{"kind":"Name","value":"enabled"}}}]}}]}]}}]} as unknown as DocumentNode<CodeNodeEnableMutation, CodeNodeEnableMutationVariables>;
export const CodeNodeSubmitDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeNodeSubmit"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"device"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ManagedCodeInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"queueManagedCodeCommand"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"device"},"value":{"kind":"Variable","name":{"kind":"Name","value":"device"}}},{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}]}]}}]} as unknown as DocumentNode<CodeNodeSubmitMutation, CodeNodeSubmitMutationVariables>;
export const CodeNodeReceiptDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeNodeReceipt"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"request"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"managedCodeCommand"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"request"},"value":{"kind":"Variable","name":{"kind":"Name","value":"request"}}}]}]}}]} as unknown as DocumentNode<CodeNodeReceiptQuery, CodeNodeReceiptQueryVariables>;
export const CodeNodePreviewsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeNodePreviews"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"device"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"workspace"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"managedCodePreviews"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"device"},"value":{"kind":"Variable","name":{"kind":"Name","value":"device"}}},{"kind":"Argument","name":{"kind":"Name","value":"workspace"},"value":{"kind":"Variable","name":{"kind":"Name","value":"workspace"}}}]}]}}]} as unknown as DocumentNode<CodeNodePreviewsQuery, CodeNodePreviewsQueryVariables>;
export const CodeNodeOpenPreviewDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeNodeOpenPreview"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"device"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ManagedCodePreviewInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"openManagedCodePreview"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"device"},"value":{"kind":"Variable","name":{"kind":"Name","value":"device"}}},{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}]}]}}]} as unknown as DocumentNode<CodeNodeOpenPreviewMutation, CodeNodeOpenPreviewMutationVariables>;
export const CodeNodeClosePreviewDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeNodeClosePreview"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"endpoint"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"closeManagedCodePreview"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"endpoint"},"value":{"kind":"Variable","name":{"kind":"Name","value":"endpoint"}}}]}]}}]} as unknown as DocumentNode<CodeNodeClosePreviewMutation, CodeNodeClosePreviewMutationVariables>;
export const CodeNodePreviewHandoffDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeNodePreviewHandoff"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"endpoint"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"managedCodePreviewHandoff"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"endpoint"},"value":{"kind":"Variable","name":{"kind":"Name","value":"endpoint"}}}]}]}}]} as unknown as DocumentNode<CodeNodePreviewHandoffMutation, CodeNodePreviewHandoffMutationVariables>;
export const CodeWorkspaceInventoryDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeWorkspaceInventory"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"device"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"managedNodeWorkspaces"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"device"},"value":{"kind":"Variable","name":{"kind":"Name","value":"device"}}}]}]}}]} as unknown as DocumentNode<CodeWorkspaceInventoryQuery, CodeWorkspaceInventoryQueryVariables>;
export const CodeWorkspaceReceiptDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeWorkspaceReceipt"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"request"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"managedWorkspaceRequest"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"request"},"value":{"kind":"Variable","name":{"kind":"Name","value":"request"}}}]}]}}]} as unknown as DocumentNode<CodeWorkspaceReceiptQuery, CodeWorkspaceReceiptQueryVariables>;
export const CodeWorkspaceSubmitDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeWorkspaceSubmit"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"device"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ManagedWorkspaceInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"queueManagedWorkspaceRequest"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"device"},"value":{"kind":"Variable","name":{"kind":"Name","value":"device"}}},{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}]}]}}]} as unknown as DocumentNode<CodeWorkspaceSubmitMutation, CodeWorkspaceSubmitMutationVariables>;
export const CodeWorkspaceRepositoriesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeWorkspaceRepositories"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"projects"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"100"}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"fullName"}},{"kind":"Field","name":{"kind":"Name","value":"private"}},{"kind":"Field","name":{"kind":"Name","value":"archived"}},{"kind":"Field","name":{"kind":"Name","value":"leftOut"}},{"kind":"Field","name":{"kind":"Name","value":"gone"}},{"kind":"Field","name":{"kind":"Name","value":"access"}}]}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}}]}}]}}]} as unknown as DocumentNode<CodeWorkspaceRepositoriesQuery, CodeWorkspaceRepositoriesQueryVariables>;
export const CodeNodeProviderLoginDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"subscription","name":{"kind":"Name","value":"CodeNodeProviderLogin"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"device"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"workspace"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"generation"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"provider"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"managedCodeProviderLogin"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"device"},"value":{"kind":"Variable","name":{"kind":"Name","value":"device"}}},{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"ObjectValue","fields":[{"kind":"ObjectField","name":{"kind":"Name","value":"workspace"},"value":{"kind":"Variable","name":{"kind":"Name","value":"workspace"}}},{"kind":"ObjectField","name":{"kind":"Name","value":"generation"},"value":{"kind":"Variable","name":{"kind":"Name","value":"generation"}}},{"kind":"ObjectField","name":{"kind":"Name","value":"provider"},"value":{"kind":"Variable","name":{"kind":"Name","value":"provider"}}}]}}]}]}}]} as unknown as DocumentNode<CodeNodeProviderLoginSubscription, CodeNodeProviderLoginSubscriptionVariables>;
export const CodeNodeProviderReplyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeNodeProviderReply"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"session"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"code"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"replyManagedCodeProviderLogin"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"session"},"value":{"kind":"Variable","name":{"kind":"Name","value":"session"}}},{"kind":"Argument","name":{"kind":"Name","value":"code"},"value":{"kind":"Variable","name":{"kind":"Name","value":"code"}}}]}]}}]} as unknown as DocumentNode<CodeNodeProviderReplyMutation, CodeNodeProviderReplyMutationVariables>;
export const CodeMobileInventoryDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeMobileInventory"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"capabilities"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}},{"kind":"Field","name":{"kind":"Name","value":"mobileTools"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"receivedAt"}},{"kind":"Field","name":{"kind":"Name","value":"apple"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"simulatorRuntimes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"entries"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"identifier"}},{"kind":"Field","name":{"kind":"Name","value":"version"}},{"kind":"Field","name":{"kind":"Name","value":"available"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"deviceTypes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"entries"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"identifier"}}]}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"android"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sdkPackages"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"entries"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"emulator"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"version"}}]}}]}}]}}]}}]}}]} as unknown as DocumentNode<CodeMobileInventoryQuery, CodeMobileInventoryQueryVariables>;
export const CodeInboxNodesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeInboxNodes"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"devices"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"200"}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}},{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"distribution"}},{"kind":"Field","name":{"kind":"Name","value":"status"}}]}}]}}]}}]}}]} as unknown as DocumentNode<CodeInboxNodesQuery, CodeInboxNodesQueryVariables>;
export const CodeSessionReferencesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeSessionReferences"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"imported"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"first"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"agentSessionReferences"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"imported"},"value":{"kind":"Variable","name":{"kind":"Name","value":"imported"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CodeSessionFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"devices"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"200"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CodeSessionFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentSessionReference"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"sessionId"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"startedAt"}},{"kind":"Field","name":{"kind":"Name","value":"activityAt"}},{"kind":"Field","name":{"kind":"Name","value":"importedAt"}},{"kind":"Field","name":{"kind":"Name","value":"listed"}}]}}]} as unknown as DocumentNode<CodeSessionReferencesQuery, CodeSessionReferencesQueryVariables>;
export const CodeSessionContentDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeSessionContent"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"agentSessionContent"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"reference"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CodeSessionFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"entries"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sequence"}},{"kind":"Field","name":{"kind":"Name","value":"content"}}]}},{"kind":"Field","name":{"kind":"Name","value":"more"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CodeSessionFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentSessionReference"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"sessionId"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"startedAt"}},{"kind":"Field","name":{"kind":"Name","value":"activityAt"}},{"kind":"Field","name":{"kind":"Name","value":"importedAt"}},{"kind":"Field","name":{"kind":"Name","value":"listed"}}]}}]} as unknown as DocumentNode<CodeSessionContentQuery, CodeSessionContentQueryVariables>;
export const CodeSessionStartChoicesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"CodeSessionStartChoices"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"agentThreadStartTargets"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"}},{"kind":"Field","name":{"kind":"Name","value":"project"}},{"kind":"Field","name":{"kind":"Name","value":"folder"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"projects"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"100"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"group"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"fullName"}},{"kind":"Field","name":{"kind":"Name","value":"archived"}},{"kind":"Field","name":{"kind":"Name","value":"gone"}}]}}]}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"devices"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"200"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"status"}}]}}]}}]}}]}}]} as unknown as DocumentNode<CodeSessionStartChoicesQuery, CodeSessionStartChoicesQueryVariables>;
export const CodeSessionImportDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeSessionImport"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"reference"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"importAgentSession"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"reference"},"value":{"kind":"Variable","name":{"kind":"Name","value":"reference"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CodeSessionFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CodeSessionFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AgentSessionReference"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"program"}},{"kind":"Field","name":{"kind":"Name","value":"sessionId"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"startedAt"}},{"kind":"Field","name":{"kind":"Name","value":"activityAt"}},{"kind":"Field","name":{"kind":"Name","value":"importedAt"}},{"kind":"Field","name":{"kind":"Name","value":"listed"}}]}}]} as unknown as DocumentNode<CodeSessionImportMutation, CodeSessionImportMutationVariables>;
export const CodeSessionForgetDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeSessionForget"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"reference"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"removeAgentSessionImport"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"reference"},"value":{"kind":"Variable","name":{"kind":"Name","value":"reference"}}}]}]}}]} as unknown as DocumentNode<CodeSessionForgetMutation, CodeSessionForgetMutationVariables>;
export const CodeSessionStartDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CodeSessionStart"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"AgentSessionStartInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"startAgentSession"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"launch"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"cause"}},{"kind":"Field","name":{"kind":"Name","value":"thread"}}]}}]}}]} as unknown as DocumentNode<CodeSessionStartMutation, CodeSessionStartMutationVariables>;
export const QueueContainerActionDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"QueueContainerAction"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ContainerActionInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"queueContainerAction"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}}]}}]}}]} as unknown as DocumentNode<QueueContainerActionMutation, QueueContainerActionMutationVariables>;
export const ContainerActionStatusDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ContainerActionStatus"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containerAction"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}}]}}]}}]} as unknown as DocumentNode<ContainerActionStatusQuery, ContainerActionStatusQueryVariables>;
export const ContainersDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Containers"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containers"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ContainerInventory"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ContainerInventory"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Container"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"actionsAvailable"}},{"kind":"Field","name":{"kind":"Name","value":"managedApplicationId"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"image"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"health"}},{"kind":"Field","name":{"kind":"Name","value":"ports"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"composeProject"}},{"kind":"Field","name":{"kind":"Name","value":"composeService"}},{"kind":"Field","name":{"kind":"Name","value":"composeWorkingDir"}},{"kind":"Field","name":{"kind":"Name","value":"composeFiles"}},{"kind":"Field","name":{"kind":"Name","value":"composeProjectState"}},{"kind":"Field","name":{"kind":"Name","value":"composeAdopted"}},{"kind":"Field","name":{"kind":"Name","value":"composeAdoptedWorkingDir"}},{"kind":"Field","name":{"kind":"Name","value":"composeAdoptedFiles"}}]}}]} as unknown as DocumentNode<ContainersQuery, ContainersQueryVariables>;
export const ContainersWithUsageDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ContainersWithUsage"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containers"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ContainerInventory"}},{"kind":"Field","alias":{"kind":"Name","value":"usage"},"name":{"kind":"Name","value":"use"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"cpuPercent"}},{"kind":"Field","name":{"kind":"Name","value":"memoryBytes"}},{"kind":"Field","name":{"kind":"Name","value":"memoryLimitBytes"}},{"kind":"Field","name":{"kind":"Name","value":"at"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ContainerInventory"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Container"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"actionsAvailable"}},{"kind":"Field","name":{"kind":"Name","value":"managedApplicationId"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"image"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"health"}},{"kind":"Field","name":{"kind":"Name","value":"ports"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"composeProject"}},{"kind":"Field","name":{"kind":"Name","value":"composeService"}},{"kind":"Field","name":{"kind":"Name","value":"composeWorkingDir"}},{"kind":"Field","name":{"kind":"Name","value":"composeFiles"}},{"kind":"Field","name":{"kind":"Name","value":"composeProjectState"}},{"kind":"Field","name":{"kind":"Name","value":"composeAdopted"}},{"kind":"Field","name":{"kind":"Name","value":"composeAdoptedWorkingDir"}},{"kind":"Field","name":{"kind":"Name","value":"composeAdoptedFiles"}}]}}]} as unknown as DocumentNode<ContainersWithUsageQuery, ContainersWithUsageQueryVariables>;
export const ContainerLogDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ContainerLog"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"containerId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"lines"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containerLog"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"containerId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"containerId"}}},{"kind":"Argument","name":{"kind":"Name","value":"lines"},"value":{"kind":"Variable","name":{"kind":"Name","value":"lines"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"lines"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"text"}}]}},{"kind":"Field","name":{"kind":"Name","value":"cut"}}]}}]}}]} as unknown as DocumentNode<ContainerLogQuery, ContainerLogQueryVariables>;
export const ContainerDetailDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ContainerDetail"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"containerId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containerDetail"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"containerId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"containerId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"image"}},{"kind":"Field","name":{"kind":"Name","value":"imageId"}},{"kind":"Field","name":{"kind":"Name","value":"command"}},{"kind":"Field","name":{"kind":"Name","value":"workingDir"}},{"kind":"Field","name":{"kind":"Name","value":"user"}},{"kind":"Field","name":{"kind":"Name","value":"restartPolicy"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"exitCode"}},{"kind":"Field","name":{"kind":"Name","value":"startedAt"}},{"kind":"Field","name":{"kind":"Name","value":"finishedAt"}},{"kind":"Field","name":{"kind":"Name","value":"restartCount"}},{"kind":"Field","name":{"kind":"Name","value":"healthCheck"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"test"}},{"kind":"Field","name":{"kind":"Name","value":"intervalSeconds"}}]}},{"kind":"Field","name":{"kind":"Name","value":"health"}},{"kind":"Field","name":{"kind":"Name","value":"failingStreak"}},{"kind":"Field","name":{"kind":"Name","value":"lastHealthRun"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"endedAt"}},{"kind":"Field","name":{"kind":"Name","value":"exitCode"}}]}},{"kind":"Field","name":{"kind":"Name","value":"mounts"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"type"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"source"}},{"kind":"Field","name":{"kind":"Name","value":"destination"}},{"kind":"Field","name":{"kind":"Name","value":"readOnly"}}]}},{"kind":"Field","name":{"kind":"Name","value":"networks"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"network"}},{"kind":"Field","name":{"kind":"Name","value":"ipv4"}},{"kind":"Field","name":{"kind":"Name","value":"ipv6"}},{"kind":"Field","name":{"kind":"Name","value":"gateway"}},{"kind":"Field","name":{"kind":"Name","value":"macAddress"}}]}},{"kind":"Field","name":{"kind":"Name","value":"labels"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"value"}}]}},{"kind":"Field","name":{"kind":"Name","value":"environmentNames"}},{"kind":"Field","name":{"kind":"Name","value":"processes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pid"}},{"kind":"Field","name":{"kind":"Name","value":"user"}},{"kind":"Field","name":{"kind":"Name","value":"command"}}]}}]}}]}}]} as unknown as DocumentNode<ContainerDetailQuery, ContainerDetailQueryVariables>;
export const ContainerStorageDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ContainerStorage"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containerStorage"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"images"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"tag"}},{"kind":"Field","name":{"kind":"Name","value":"size"}},{"kind":"Field","name":{"kind":"Name","value":"sharedSize"}},{"kind":"Field","name":{"kind":"Name","value":"uniqueSize"}},{"kind":"Field","name":{"kind":"Name","value":"created"}},{"kind":"Field","name":{"kind":"Name","value":"containerCount"}},{"kind":"Field","name":{"kind":"Name","value":"containers"}}]}},{"kind":"Field","name":{"kind":"Name","value":"volumes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"driver"}},{"kind":"Field","name":{"kind":"Name","value":"size"}},{"kind":"Field","name":{"kind":"Name","value":"containerCount"}},{"kind":"Field","name":{"kind":"Name","value":"containers"}}]}},{"kind":"Field","name":{"kind":"Name","value":"usage"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"type"}},{"kind":"Field","name":{"kind":"Name","value":"totalCount"}},{"kind":"Field","name":{"kind":"Name","value":"activeCount"}},{"kind":"Field","name":{"kind":"Name","value":"size"}},{"kind":"Field","name":{"kind":"Name","value":"reclaimable"}}]}}]}}]}}]} as unknown as DocumentNode<ContainerStorageQuery, ContainerStorageQueryVariables>;
export const ContainerNetworksDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ContainerNetworks"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containerNetworks"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"driver"}},{"kind":"Field","name":{"kind":"Name","value":"scope"}},{"kind":"Field","name":{"kind":"Name","value":"internal"}},{"kind":"Field","name":{"kind":"Name","value":"containers"}}]}}]}}]} as unknown as DocumentNode<ContainerNetworksQuery, ContainerNetworksQueryVariables>;
export const ContainerImageUpdatesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ContainerImageUpdates"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containerImageUpdates"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containerId"}},{"kind":"Field","name":{"kind":"Name","value":"container"}},{"kind":"Field","name":{"kind":"Name","value":"image"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"localDigest"}},{"kind":"Field","name":{"kind":"Name","value":"registryDigest"}}]}}]}}]} as unknown as DocumentNode<ContainerImageUpdatesQuery, ContainerImageUpdatesQueryVariables>;
export const StartContainerFollowDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"StartContainerFollow"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"containerId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"requestId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"tail"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"startContainerFollow"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"containerId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"containerId"}}},{"kind":"Argument","name":{"kind":"Name","value":"requestId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"requestId"}}},{"kind":"Argument","name":{"kind":"Name","value":"tail"},"value":{"kind":"Variable","name":{"kind":"Name","value":"tail"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"followId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"containerId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}}]}}]}}]} as unknown as DocumentNode<StartContainerFollowMutation, StartContainerFollowMutationVariables>;
export const ContainerFollowStatusDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ContainerFollowStatus"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"requestId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containerFollowStatus"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"requestId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"requestId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"followId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"containerId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}}]}}]}}]} as unknown as DocumentNode<ContainerFollowStatusQuery, ContainerFollowStatusQueryVariables>;
export const ContainerFollowPageDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ContainerFollowPage"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"followId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pageContainerFollow"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"followId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"followId"}}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"receipt"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"followId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"containerId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}}]}},{"kind":"Field","name":{"kind":"Name","value":"entries"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sequence"}},{"kind":"Field","name":{"kind":"Name","value":"text"}},{"kind":"Field","name":{"kind":"Name","value":"cut"}}]}},{"kind":"Field","name":{"kind":"Name","value":"gap"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"earliestSequence"}}]}},{"kind":"Field","name":{"kind":"Name","value":"nextCursor"}}]}}]}}]} as unknown as DocumentNode<ContainerFollowPageMutation, ContainerFollowPageMutationVariables>;
export const StopContainerFollowDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"StopContainerFollow"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"followId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"stopContainerFollow"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"followId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"followId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"followId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}}]}}]}}]} as unknown as DocumentNode<StopContainerFollowMutation, StopContainerFollowMutationVariables>;
export const ContainerInventorySummaryDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ContainerInventorySummary"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containers"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","alias":{"kind":"Name","value":"containerId"},"name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"image"}},{"kind":"Field","alias":{"kind":"Name","value":"observedState"},"name":{"kind":"Name","value":"state"}},{"kind":"Field","alias":{"kind":"Name","value":"observedHealth"},"name":{"kind":"Name","value":"health"}},{"kind":"Field","name":{"kind":"Name","value":"ports"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"managedApplicationId"}}]}}]}}]} as unknown as DocumentNode<ContainerInventorySummaryQuery, ContainerInventorySummaryQueryVariables>;
export const DeviceHostsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"DeviceHosts"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"devices"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"200"}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}},{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"host"}},{"kind":"Field","name":{"kind":"Name","value":"metricsSource"}}]}}]}}]}}]}}]} as unknown as DocumentNode<DeviceHostsQuery, DeviceHostsQueryVariables>;
export const DeviceNamesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"DeviceNames"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"devices"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"200"}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}},{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}}]}}]}}]} as unknown as DocumentNode<DeviceNamesQuery, DeviceNamesQueryVariables>;
export const DevicesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Devices"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"filter"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"DeviceFilter"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"sort"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"DeviceSort"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"first"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"devices"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"filter"},"value":{"kind":"Variable","name":{"kind":"Name","value":"filter"}}},{"kind":"Argument","name":{"kind":"Name","value":"sort"},"value":{"kind":"Variable","name":{"kind":"Name","value":"sort"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"totalCount"}},{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}},{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"host"}},{"kind":"Field","name":{"kind":"Name","value":"ip"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}},{"kind":"Field","name":{"kind":"Name","value":"maintenance"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"uptime"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"window"},"value":{"kind":"EnumValue","value":"DAY"}}]},{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"distribution"}},{"kind":"Field","name":{"kind":"Name","value":"macAddress"}},{"kind":"Field","name":{"kind":"Name","value":"metricsSource"}},{"kind":"Field","name":{"kind":"Name","value":"readings"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CardReadings"}}]}},{"kind":"Field","name":{"kind":"Name","value":"batteries"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"state"}}]}},{"kind":"Field","name":{"kind":"Name","value":"accessWarnings"}},{"kind":"Field","name":{"kind":"Name","value":"webInterfaces"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"WebInterfaceFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"rdp"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}}]}},{"kind":"Field","name":{"kind":"Name","value":"vnc"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"username"}}]}},{"kind":"Field","name":{"kind":"Name","value":"ssh"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"hostKey"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"checks"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"paused"}},{"kind":"Field","name":{"kind":"Name","value":"heartbeats"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"50"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"responseTimeMs"}},{"kind":"Field","name":{"kind":"Name","value":"message"}}]}}]}}]}}]}}]}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CardReadings"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Readings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"cpuPercent"}},{"kind":"Field","name":{"kind":"Name","value":"memoryPercent"}},{"kind":"Field","name":{"kind":"Name","value":"diskPercent"}},{"kind":"Field","name":{"kind":"Name","value":"diskMount"}},{"kind":"Field","name":{"kind":"Name","value":"otherDrives"}},{"kind":"Field","name":{"kind":"Name","value":"vramPercent"}},{"kind":"Field","name":{"kind":"Name","value":"vramGpu"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"index"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"vendor"}},{"kind":"Field","name":{"kind":"Name","value":"hasVram"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WebInterfaceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebInterface"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"openIn"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedFingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedAt"}}]}}]} as unknown as DocumentNode<DevicesQuery, DevicesQueryVariables>;
export const TagsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Tags"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"tags"}}]}}]} as unknown as DocumentNode<TagsQuery, TagsQueryVariables>;
export const DeviceStatusChangedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"subscription","name":{"kind":"Name","value":"DeviceStatusChanged"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deviceStatusChanged"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"NullValue"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"at"}}]}}]}}]} as unknown as DocumentNode<DeviceStatusChangedSubscription, DeviceStatusChangedSubscriptionVariables>;
export const CardReadingsAddedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"subscription","name":{"kind":"Name","value":"CardReadingsAdded"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"metricsAdded"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"NullValue"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"readings"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CardReadings"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CardReadings"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Readings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"cpuPercent"}},{"kind":"Field","name":{"kind":"Name","value":"memoryPercent"}},{"kind":"Field","name":{"kind":"Name","value":"diskPercent"}},{"kind":"Field","name":{"kind":"Name","value":"diskMount"}},{"kind":"Field","name":{"kind":"Name","value":"otherDrives"}},{"kind":"Field","name":{"kind":"Name","value":"vramPercent"}},{"kind":"Field","name":{"kind":"Name","value":"vramGpu"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"index"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"vendor"}},{"kind":"Field","name":{"kind":"Name","value":"hasVram"}}]}}]}}]} as unknown as DocumentNode<CardReadingsAddedSubscription, CardReadingsAddedSubscriptionVariables>;
export const DeviceDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Device"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"DeviceDetailFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WebInterfaceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebInterface"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"openIn"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedFingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedAt"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WebInterfaceSuggestionFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebInterfaceSuggestion"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"checkId"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"label"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"DeviceDetailFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Device"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"host"}},{"kind":"Field","name":{"kind":"Name","value":"ip"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"distribution"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}},{"kind":"Field","name":{"kind":"Name","value":"maintenance"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"site"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"ssh"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"auth"}},{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}},{"kind":"Field","name":{"kind":"Name","value":"hostKey"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"algorithm"}},{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"macAddress"}},{"kind":"Field","name":{"kind":"Name","value":"metricsSource"}},{"kind":"Field","name":{"kind":"Name","value":"metricsStale"}},{"kind":"Field","name":{"kind":"Name","value":"daemonVersion"}},{"kind":"Field","name":{"kind":"Name","value":"daemonNeed"}},{"kind":"Field","name":{"kind":"Name","value":"sessionLimit"}},{"kind":"Field","name":{"kind":"Name","value":"accessWarnings"}},{"kind":"Field","name":{"kind":"Name","value":"rdp"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"domain"}},{"kind":"Field","name":{"kind":"Name","value":"security"}},{"kind":"Field","name":{"kind":"Name","value":"ignoreCertificate"}},{"kind":"Field","name":{"kind":"Name","value":"resizeMethod"}},{"kind":"Field","name":{"kind":"Name","value":"audioOut"}},{"kind":"Field","name":{"kind":"Name","value":"microphone"}},{"kind":"Field","name":{"kind":"Name","value":"sharedDrive"}},{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}},{"kind":"Field","name":{"kind":"Name","value":"serverCertificate"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"subject"}},{"kind":"Field","name":{"kind":"Name","value":"notAfter"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"vnc"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}},{"kind":"Field","name":{"kind":"Name","value":"credentialSource"}},{"kind":"Field","name":{"kind":"Name","value":"serverCertificate"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"subject"}},{"kind":"Field","name":{"kind":"Name","value":"notAfter"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"transfer"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"upload"}},{"kind":"Field","name":{"kind":"Name","value":"download"}},{"kind":"Field","name":{"kind":"Name","value":"copy"}},{"kind":"Field","name":{"kind":"Name","value":"paste"}}]}},{"kind":"Field","name":{"kind":"Name","value":"webInterfaces"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"WebInterfaceFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"webInterfaceSuggestions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"WebInterfaceSuggestionFields"}}]}},{"kind":"Field","alias":{"kind":"Name","value":"day"},"name":{"kind":"Name","value":"uptime"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"window"},"value":{"kind":"EnumValue","value":"DAY"}}]},{"kind":"Field","alias":{"kind":"Name","value":"week"},"name":{"kind":"Name","value":"uptime"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"window"},"value":{"kind":"EnumValue","value":"WEEK"}}]},{"kind":"Field","alias":{"kind":"Name","value":"month"},"name":{"kind":"Name","value":"uptime"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"window"},"value":{"kind":"EnumValue","value":"MONTH"}}]}]}}]} as unknown as DocumentNode<DeviceQuery, DeviceQueryVariables>;
export const SitesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Sites"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sites"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"subnet"}}]}}]}}]} as unknown as DocumentNode<SitesQuery, SitesQueryVariables>;
export const CreateSiteDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CreateSite"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"name"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"subnet"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Cidr"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"createSite"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"name"},"value":{"kind":"Variable","name":{"kind":"Name","value":"name"}}},{"kind":"Argument","name":{"kind":"Name","value":"subnet"},"value":{"kind":"Variable","name":{"kind":"Name","value":"subnet"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"subnet"}}]}}]}}]} as unknown as DocumentNode<CreateSiteMutation, CreateSiteMutationVariables>;
export const CreateDeviceDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CreateDevice"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"CreateDeviceInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"createDevice"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"DeviceDetailFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WebInterfaceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebInterface"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"openIn"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedFingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedAt"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WebInterfaceSuggestionFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebInterfaceSuggestion"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"checkId"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"label"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"DeviceDetailFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Device"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"host"}},{"kind":"Field","name":{"kind":"Name","value":"ip"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"distribution"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}},{"kind":"Field","name":{"kind":"Name","value":"maintenance"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"site"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"ssh"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"auth"}},{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}},{"kind":"Field","name":{"kind":"Name","value":"hostKey"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"algorithm"}},{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"macAddress"}},{"kind":"Field","name":{"kind":"Name","value":"metricsSource"}},{"kind":"Field","name":{"kind":"Name","value":"metricsStale"}},{"kind":"Field","name":{"kind":"Name","value":"daemonVersion"}},{"kind":"Field","name":{"kind":"Name","value":"daemonNeed"}},{"kind":"Field","name":{"kind":"Name","value":"sessionLimit"}},{"kind":"Field","name":{"kind":"Name","value":"accessWarnings"}},{"kind":"Field","name":{"kind":"Name","value":"rdp"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"domain"}},{"kind":"Field","name":{"kind":"Name","value":"security"}},{"kind":"Field","name":{"kind":"Name","value":"ignoreCertificate"}},{"kind":"Field","name":{"kind":"Name","value":"resizeMethod"}},{"kind":"Field","name":{"kind":"Name","value":"audioOut"}},{"kind":"Field","name":{"kind":"Name","value":"microphone"}},{"kind":"Field","name":{"kind":"Name","value":"sharedDrive"}},{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}},{"kind":"Field","name":{"kind":"Name","value":"serverCertificate"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"subject"}},{"kind":"Field","name":{"kind":"Name","value":"notAfter"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"vnc"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}},{"kind":"Field","name":{"kind":"Name","value":"credentialSource"}},{"kind":"Field","name":{"kind":"Name","value":"serverCertificate"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"subject"}},{"kind":"Field","name":{"kind":"Name","value":"notAfter"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"transfer"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"upload"}},{"kind":"Field","name":{"kind":"Name","value":"download"}},{"kind":"Field","name":{"kind":"Name","value":"copy"}},{"kind":"Field","name":{"kind":"Name","value":"paste"}}]}},{"kind":"Field","name":{"kind":"Name","value":"webInterfaces"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"WebInterfaceFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"webInterfaceSuggestions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"WebInterfaceSuggestionFields"}}]}},{"kind":"Field","alias":{"kind":"Name","value":"day"},"name":{"kind":"Name","value":"uptime"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"window"},"value":{"kind":"EnumValue","value":"DAY"}}]},{"kind":"Field","alias":{"kind":"Name","value":"week"},"name":{"kind":"Name","value":"uptime"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"window"},"value":{"kind":"EnumValue","value":"WEEK"}}]},{"kind":"Field","alias":{"kind":"Name","value":"month"},"name":{"kind":"Name","value":"uptime"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"window"},"value":{"kind":"EnumValue","value":"MONTH"}}]}]}}]} as unknown as DocumentNode<CreateDeviceMutation, CreateDeviceMutationVariables>;
export const UpdateDeviceDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"UpdateDevice"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"UpdateDeviceInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"updateDevice"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"DeviceDetailFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WebInterfaceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebInterface"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"openIn"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedFingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedAt"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WebInterfaceSuggestionFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebInterfaceSuggestion"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"checkId"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"label"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"DeviceDetailFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Device"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"host"}},{"kind":"Field","name":{"kind":"Name","value":"ip"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"distribution"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}},{"kind":"Field","name":{"kind":"Name","value":"maintenance"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"site"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"ssh"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"auth"}},{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}},{"kind":"Field","name":{"kind":"Name","value":"hostKey"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"algorithm"}},{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"macAddress"}},{"kind":"Field","name":{"kind":"Name","value":"metricsSource"}},{"kind":"Field","name":{"kind":"Name","value":"metricsStale"}},{"kind":"Field","name":{"kind":"Name","value":"daemonVersion"}},{"kind":"Field","name":{"kind":"Name","value":"daemonNeed"}},{"kind":"Field","name":{"kind":"Name","value":"sessionLimit"}},{"kind":"Field","name":{"kind":"Name","value":"accessWarnings"}},{"kind":"Field","name":{"kind":"Name","value":"rdp"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"domain"}},{"kind":"Field","name":{"kind":"Name","value":"security"}},{"kind":"Field","name":{"kind":"Name","value":"ignoreCertificate"}},{"kind":"Field","name":{"kind":"Name","value":"resizeMethod"}},{"kind":"Field","name":{"kind":"Name","value":"audioOut"}},{"kind":"Field","name":{"kind":"Name","value":"microphone"}},{"kind":"Field","name":{"kind":"Name","value":"sharedDrive"}},{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}},{"kind":"Field","name":{"kind":"Name","value":"serverCertificate"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"subject"}},{"kind":"Field","name":{"kind":"Name","value":"notAfter"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"vnc"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}},{"kind":"Field","name":{"kind":"Name","value":"credentialSource"}},{"kind":"Field","name":{"kind":"Name","value":"serverCertificate"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"subject"}},{"kind":"Field","name":{"kind":"Name","value":"notAfter"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"transfer"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"upload"}},{"kind":"Field","name":{"kind":"Name","value":"download"}},{"kind":"Field","name":{"kind":"Name","value":"copy"}},{"kind":"Field","name":{"kind":"Name","value":"paste"}}]}},{"kind":"Field","name":{"kind":"Name","value":"webInterfaces"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"WebInterfaceFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"webInterfaceSuggestions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"WebInterfaceSuggestionFields"}}]}},{"kind":"Field","alias":{"kind":"Name","value":"day"},"name":{"kind":"Name","value":"uptime"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"window"},"value":{"kind":"EnumValue","value":"DAY"}}]},{"kind":"Field","alias":{"kind":"Name","value":"week"},"name":{"kind":"Name","value":"uptime"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"window"},"value":{"kind":"EnumValue","value":"WEEK"}}]},{"kind":"Field","alias":{"kind":"Name","value":"month"},"name":{"kind":"Name","value":"uptime"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"window"},"value":{"kind":"EnumValue","value":"MONTH"}}]}]}}]} as unknown as DocumentNode<UpdateDeviceMutation, UpdateDeviceMutationVariables>;
export const DeleteDeviceDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"DeleteDevice"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deleteDevice"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}]}]}}]} as unknown as DocumentNode<DeleteDeviceMutation, DeleteDeviceMutationVariables>;
export const SetSshCredentialDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SetSshCredential"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"credential"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"SshCredentialInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setSshCredential"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"credential"},"value":{"kind":"Variable","name":{"kind":"Name","value":"credential"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}}]}}]}}]} as unknown as DocumentNode<SetSshCredentialMutation, SetSshCredentialMutationVariables>;
export const ClearSshCredentialDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ClearSshCredential"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"clearSshCredential"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}}]}}]}}]} as unknown as DocumentNode<ClearSshCredentialMutation, ClearSshCredentialMutationVariables>;
export const ClearRdpCredentialDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ClearRdpCredential"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"clearRdpCredential"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}}]}}]}}]} as unknown as DocumentNode<ClearRdpCredentialMutation, ClearRdpCredentialMutationVariables>;
export const ClearVncCredentialDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ClearVncCredential"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"clearVncCredential"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}}]}}]}}]} as unknown as DocumentNode<ClearVncCredentialMutation, ClearVncCredentialMutationVariables>;
export const DeviceBeatsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"DeviceBeats"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"checks"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"heartbeats"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"50"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"responseTimeMs"}}]}}]}}]}}]}}]}}]}}]} as unknown as DocumentNode<DeviceBeatsQuery, DeviceBeatsQueryVariables>;
export const DevicePolicyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"DevicePolicy"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sessionLimit"}}]}}]}}]} as unknown as DocumentNode<DevicePolicyQuery, DevicePolicyQueryVariables>;
export const SetDevicePolicyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SetDevicePolicy"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"UpdateDeviceInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"updateDevice"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sessionLimit"}}]}}]}}]} as unknown as DocumentNode<SetDevicePolicyMutation, SetDevicePolicyMutationVariables>;
export const SetUpScreenSharingDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SetUpScreenSharing"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setUpScreenSharing"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"message"}}]}}]}}]} as unknown as DocumentNode<SetUpScreenSharingMutation, SetUpScreenSharingMutationVariables>;
export const ScreenSharingSetupOfDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ScreenSharingSetupOf"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"screenSharingSetup"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"message"}}]}}]}}]}}]} as unknown as DocumentNode<ScreenSharingSetupOfQuery, ScreenSharingSetupOfQueryVariables>;
export const MachineWorkDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"MachineWork"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"work"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"onAtMachine"}},{"kind":"Field","name":{"kind":"Name","value":"onInHub"}},{"kind":"Field","name":{"kind":"Name","value":"heldOffUntil"}},{"kind":"Field","name":{"kind":"Name","value":"excluded"}}]}}]}}]}}]} as unknown as DocumentNode<MachineWorkQuery, MachineWorkQueryVariables>;
export const SetMachineWorkDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SetMachineWork"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"on"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setDeviceWork"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"on"},"value":{"kind":"Variable","name":{"kind":"Name","value":"on"}}}]}]}}]} as unknown as DocumentNode<SetMachineWorkMutation, SetMachineWorkMutationVariables>;
export const SetMachineWorkExcludedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SetMachineWorkExcluded"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"excluded"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setDeviceWorkExcluded"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"excluded"},"value":{"kind":"Variable","name":{"kind":"Name","value":"excluded"}}}]}]}}]} as unknown as DocumentNode<SetMachineWorkExcludedMutation, SetMachineWorkExcludedMutationVariables>;
export const EventsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Events"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"filter"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"EventFilter"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"first"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"events"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"filter"},"value":{"kind":"Variable","name":{"kind":"Name","value":"filter"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}},{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"severity"}},{"kind":"Field","name":{"kind":"Name","value":"source"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"message"}}]}}]}}]}}]}}]} as unknown as DocumentNode<EventsQuery, EventsQueryVariables>;
export const EventAddedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"subscription","name":{"kind":"Name","value":"EventAdded"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"minSeverity"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Severity"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"eventAdded"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"minSeverity"},"value":{"kind":"Variable","name":{"kind":"Name","value":"minSeverity"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"severity"}},{"kind":"Field","name":{"kind":"Name","value":"source"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"message"}}]}}]}}]} as unknown as DocumentNode<EventAddedSubscription, EventAddedSubscriptionVariables>;
export const ExtensionsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Extensions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"extensions"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"key"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"built"}},{"kind":"Field","name":{"kind":"Name","value":"fixed"}},{"kind":"Field","name":{"kind":"Name","value":"on"}},{"kind":"Field","name":{"kind":"Name","value":"needs"}},{"kind":"Field","name":{"kind":"Name","value":"worksWith"}},{"kind":"Field","name":{"kind":"Name","value":"neededBy"}}]}}]}}]} as unknown as DocumentNode<ExtensionsQuery, ExtensionsQueryVariables>;
export const SetExtensionDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SetExtension"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"key"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"on"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setExtension"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"key"},"value":{"kind":"Variable","name":{"kind":"Name","value":"key"}}},{"kind":"Argument","name":{"kind":"Name","value":"on"},"value":{"kind":"Variable","name":{"kind":"Name","value":"on"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"key"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"built"}},{"kind":"Field","name":{"kind":"Name","value":"fixed"}},{"kind":"Field","name":{"kind":"Name","value":"on"}},{"kind":"Field","name":{"kind":"Name","value":"needs"}},{"kind":"Field","name":{"kind":"Name","value":"worksWith"}},{"kind":"Field","name":{"kind":"Name","value":"neededBy"}}]}}]}}]} as unknown as DocumentNode<SetExtensionMutation, SetExtensionMutationVariables>;
export const HardwareProfilesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HardwareProfiles"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hardwareProfiles"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"vendor"}},{"kind":"Field","name":{"kind":"Name","value":"pciVendor"}},{"kind":"Field","name":{"kind":"Name","value":"firmware"}},{"kind":"Field","name":{"kind":"Name","value":"graphicsPackages"}},{"kind":"Field","name":{"kind":"Name","value":"reviewed"}},{"kind":"Field","name":{"kind":"Name","value":"notice"}}]}}]}}]} as unknown as DocumentNode<HardwareProfilesQuery, HardwareProfilesQueryVariables>;
export const HubKeptCountsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HubKeptCounts"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"devices"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"200"}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"totalCount"}},{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}},{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"checks"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}}]}}]}}]}}]}}]} as unknown as DocumentNode<HubKeptCountsQuery, HubKeptCountsQueryVariables>;
export const HostingQueueAdoptedApplyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingQueueAdoptedApply"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"AdoptedApplyInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"queueAdoptedApply"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"project"}},{"kind":"Field","name":{"kind":"Name","value":"action"}},{"kind":"Field","name":{"kind":"Name","value":"pull"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"health"}}]}}]}}]} as unknown as DocumentNode<HostingQueueAdoptedApplyMutation, HostingQueueAdoptedApplyMutationVariables>;
export const HostingAdoptedApplyStatusDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingAdoptedApplyStatus"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"adoptedApply"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"project"}},{"kind":"Field","name":{"kind":"Name","value":"action"}},{"kind":"Field","name":{"kind":"Name","value":"pull"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"health"}}]}}]}}]} as unknown as DocumentNode<HostingAdoptedApplyStatusQuery, HostingAdoptedApplyStatusQueryVariables>;
export const HostingMachinesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingMachines"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"diagnose"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}},"defaultValue":{"kind":"BooleanValue","value":false}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"devices"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"100"}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}},{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"metricsSource"}},{"kind":"Field","name":{"kind":"Name","value":"metricsStale"}},{"kind":"Field","name":{"kind":"Name","value":"readings"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CardReadings"}}]}},{"kind":"Field","name":{"kind":"Name","value":"ssh"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enabled"}},{"kind":"Field","name":{"kind":"Name","value":"credentialStored"},"directives":[{"kind":"Directive","name":{"kind":"Name","value":"include"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"if"},"value":{"kind":"Variable","name":{"kind":"Name","value":"diagnose"}}}]}]},{"kind":"Field","name":{"kind":"Name","value":"hostKey"},"directives":[{"kind":"Directive","name":{"kind":"Name","value":"include"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"if"},"value":{"kind":"Variable","name":{"kind":"Name","value":"diagnose"}}}]}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"work"},"directives":[{"kind":"Directive","name":{"kind":"Name","value":"include"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"if"},"value":{"kind":"Variable","name":{"kind":"Name","value":"diagnose"}}}]}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"onAtMachine"}},{"kind":"Field","name":{"kind":"Name","value":"onInHub"}},{"kind":"Field","name":{"kind":"Name","value":"heldOffUntil"}}]}}]}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CardReadings"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Readings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"cpuPercent"}},{"kind":"Field","name":{"kind":"Name","value":"memoryPercent"}},{"kind":"Field","name":{"kind":"Name","value":"diskPercent"}},{"kind":"Field","name":{"kind":"Name","value":"diskMount"}},{"kind":"Field","name":{"kind":"Name","value":"otherDrives"}},{"kind":"Field","name":{"kind":"Name","value":"vramPercent"}},{"kind":"Field","name":{"kind":"Name","value":"vramGpu"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"index"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"vendor"}},{"kind":"Field","name":{"kind":"Name","value":"hasVram"}}]}}]}}]} as unknown as DocumentNode<HostingMachinesQuery, HostingMachinesQueryVariables>;
export const HostingQueuePruneDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingQueuePrune"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"DockerPruneInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"queueDockerPrune"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"what"}},{"kind":"Field","name":{"kind":"Name","value":"removed"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"count"}}]}},{"kind":"Field","name":{"kind":"Name","value":"networks"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"count"}}]}},{"kind":"Field","name":{"kind":"Name","value":"images"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"count"}}]}}]}}]}}]}}]} as unknown as DocumentNode<HostingQueuePruneMutation, HostingQueuePruneMutationVariables>;
export const HostingPruneStatusDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingPruneStatus"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"dockerPrune"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"what"}},{"kind":"Field","name":{"kind":"Name","value":"removed"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"count"}}]}},{"kind":"Field","name":{"kind":"Name","value":"networks"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"count"}}]}},{"kind":"Field","name":{"kind":"Name","value":"images"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"count"}}]}}]}}]}}]}}]} as unknown as DocumentNode<HostingPruneStatusQuery, HostingPruneStatusQueryVariables>;
export const HostingQueueApplyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingQueueApply"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ApplicationApplyInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"queueApplicationApply"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"health"}}]}}]}}]} as unknown as DocumentNode<HostingQueueApplyMutation, HostingQueueApplyMutationVariables>;
export const HostingApplyStatusDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingApplyStatus"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationApply"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"health"}}]}}]}}]} as unknown as DocumentNode<HostingApplyStatusQuery, HostingApplyStatusQueryVariables>;
export const HostingAppliesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingApplies"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationApplies"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"health"}}]}}]}}]} as unknown as DocumentNode<HostingAppliesQuery, HostingAppliesQueryVariables>;
export const HostingApplyLogDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingApplyLog"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationApply"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"log"}}]}}]}}]} as unknown as DocumentNode<HostingApplyLogQuery, HostingApplyLogQueryVariables>;
export const HostingApplyTargetsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingApplyTargets"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationApplyTargets"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}}]} as unknown as DocumentNode<HostingApplyTargetsQuery, HostingApplyTargetsQueryVariables>;
export const HostingQueueApplyFromRepositoryDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingQueueApplyFromRepository"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ApplicationSourceInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"queueApplicationApplyFromRepository"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"health"}}]}}]}}]} as unknown as DocumentNode<HostingQueueApplyFromRepositoryMutation, HostingQueueApplyFromRepositoryMutationVariables>;
export const HostingSourceRepositoriesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingSourceRepositories"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"projects"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"100"}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"fullName"}},{"kind":"Field","name":{"kind":"Name","value":"access"}},{"kind":"Field","name":{"kind":"Name","value":"gone"}},{"kind":"Field","name":{"kind":"Name","value":"leftOut"}}]}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}}]}}]}}]} as unknown as DocumentNode<HostingSourceRepositoriesQuery, HostingSourceRepositoriesQueryVariables>;
export const HostingCheckComposeDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingCheckCompose"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"file"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"composeFileCheck"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"file"},"value":{"kind":"Variable","name":{"kind":"Name","value":"file"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"syntaxValid"}},{"kind":"Field","name":{"kind":"Name","value":"problems"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"code"}},{"kind":"Field","name":{"kind":"Name","value":"severity"}},{"kind":"Field","name":{"kind":"Name","value":"line"}},{"kind":"Field","name":{"kind":"Name","value":"column"}},{"kind":"Field","name":{"kind":"Name","value":"serviceNumber"}},{"kind":"Field","name":{"kind":"Name","value":"key"}}]}},{"kind":"Field","name":{"kind":"Name","value":"cut"}}]}}]}}]} as unknown as DocumentNode<HostingCheckComposeQuery, HostingCheckComposeQueryVariables>;
export const HostingComposeFromRunDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingComposeFromRun"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"command"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"composeFromDockerRun"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"command"},"value":{"kind":"Variable","name":{"kind":"Name","value":"command"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"composeFile"}},{"kind":"Field","name":{"kind":"Name","value":"refusal"}},{"kind":"Field","name":{"kind":"Name","value":"refusedAt"}},{"kind":"Field","name":{"kind":"Name","value":"notes"}},{"kind":"Field","name":{"kind":"Name","value":"notConverted"}}]}}]}}]} as unknown as DocumentNode<HostingComposeFromRunQuery, HostingComposeFromRunQueryVariables>;
export const HostingQueueBackDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingQueueBack"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"applicationId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"queueApplicationBack"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"applicationId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"applicationId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"health"}},{"kind":"Field","name":{"kind":"Name","value":"dataNotRestored"}}]}}]}}]} as unknown as DocumentNode<HostingQueueBackMutation, HostingQueueBackMutationVariables>;
export const HostingBackStatusDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingBackStatus"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationBack"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"health"}},{"kind":"Field","name":{"kind":"Name","value":"dataNotRestored"}}]}}]}}]} as unknown as DocumentNode<HostingBackStatusQuery, HostingBackStatusQueryVariables>;
export const HostingApplicationConfigurationDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingApplicationConfiguration"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"applicationId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"managedApplicationConfig"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"applicationId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"applicationId"}}},{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"recorded"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"version"}},{"kind":"Field","name":{"kind":"Name","value":"recordedAt"}},{"kind":"Field","name":{"kind":"Name","value":"services"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"service"}},{"kind":"Field","name":{"kind":"Name","value":"restartPolicy"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"failureLimit"}}]}}]}}]}}]}}]}}]} as unknown as DocumentNode<HostingApplicationConfigurationQuery, HostingApplicationConfigurationQueryVariables>;
export const HostingIngressInspectDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingIngressInspect"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"connection"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"request"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hostingDomainIngress"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"connectionId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"connection"}}},{"kind":"Argument","name":{"kind":"Name","value":"requestId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"request"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"connectionId"}},{"kind":"Field","name":{"kind":"Name","value":"zone"}},{"kind":"Field","name":{"kind":"Name","value":"modes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"available"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}}]}},{"kind":"Field","name":{"kind":"Name","value":"current"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"record"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"value"}}]}},{"kind":"Field","name":{"kind":"Name","value":"configurationMatches"}},{"kind":"Field","name":{"kind":"Name","value":"guidanceState"}}]}},{"kind":"Field","name":{"kind":"Name","value":"proposal"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"connectionId"}},{"kind":"Field","name":{"kind":"Name","value":"zone"}},{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"record"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"value"}}]}},{"kind":"Field","name":{"kind":"Name","value":"digest"}},{"kind":"Field","name":{"kind":"Name","value":"expectedRevision"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"reviewPath"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"configurationMatches"}},{"kind":"Field","name":{"kind":"Name","value":"guidanceState"}}]}},{"kind":"Field","name":{"kind":"Name","value":"dnsProof"}},{"kind":"Field","name":{"kind":"Name","value":"originReachability"}},{"kind":"Field","name":{"kind":"Name","value":"certificate"}},{"kind":"Field","name":{"kind":"Name","value":"serving"}}]}}]}}]} as unknown as DocumentNode<HostingIngressInspectQuery, HostingIngressInspectQueryVariables>;
export const HostingIngressPrepareDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingIngressPrepare"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"HostingDomainIngressInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"prepareHostingDomainIngress"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"connectionId"}},{"kind":"Field","name":{"kind":"Name","value":"zone"}},{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"record"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"value"}}]}},{"kind":"Field","name":{"kind":"Name","value":"digest"}},{"kind":"Field","name":{"kind":"Name","value":"expectedRevision"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"reviewPath"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"configurationMatches"}},{"kind":"Field","name":{"kind":"Name","value":"guidanceState"}}]}}]}}]} as unknown as DocumentNode<HostingIngressPrepareMutation, HostingIngressPrepareMutationVariables>;
export const HostingIngressSelectDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingIngressSelect"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"HostingDomainIngressSelection"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"selectHostingDomainIngress"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"connectionId"}},{"kind":"Field","name":{"kind":"Name","value":"zone"}},{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"record"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"value"}}]}},{"kind":"Field","name":{"kind":"Name","value":"digest"}},{"kind":"Field","name":{"kind":"Name","value":"expectedRevision"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"reviewPath"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"configurationMatches"}},{"kind":"Field","name":{"kind":"Name","value":"guidanceState"}}]}}]}}]} as unknown as DocumentNode<HostingIngressSelectMutation, HostingIngressSelectMutationVariables>;
export const HostingWildcardPreviewDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingWildcardPreview"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"connection"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"revision"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hostingDomainWildcardPreview"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"connectionId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"connection"}}},{"kind":"Argument","name":{"kind":"Name","value":"expectedIngressRevision"},"value":{"kind":"Variable","name":{"kind":"Name","value":"revision"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"connectionId"}},{"kind":"Field","name":{"kind":"Name","value":"zone"}},{"kind":"Field","name":{"kind":"Name","value":"ingressRevision"}},{"kind":"Field","name":{"kind":"Name","value":"digest"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"action"}},{"kind":"Field","name":{"kind":"Name","value":"desired"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"owner"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"value"}},{"kind":"Field","name":{"kind":"Name","value":"ttlSeconds"}}]}},{"kind":"Field","name":{"kind":"Name","value":"evidence"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"ownership"}},{"kind":"Field","name":{"kind":"Name","value":"wildcard"}},{"kind":"Field","name":{"kind":"Name","value":"apex"}},{"kind":"Field","name":{"kind":"Name","value":"explicitRecords"}},{"kind":"Field","name":{"kind":"Name","value":"delegation"}},{"kind":"Field","name":{"kind":"Name","value":"originReachability"}},{"kind":"Field","name":{"kind":"Name","value":"certificateCoverage"}},{"kind":"Field","name":{"kind":"Name","value":"serving"}}]}}]}}]}}]} as unknown as DocumentNode<HostingWildcardPreviewQuery, HostingWildcardPreviewQueryVariables>;
export const HostingDomainZonesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingDomainZones"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hostingDomainZones"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"zone"}},{"kind":"Field","name":{"kind":"Name","value":"state"}}]}}]}}]} as unknown as DocumentNode<HostingDomainZonesQuery, HostingDomainZonesQueryVariables>;
export const HostingDomainStatusDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingDomainStatus"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hostingDomainStatus"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"zone"}},{"kind":"Field","name":{"kind":"Name","value":"proposedZone"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"reviewPath"}},{"kind":"Field","name":{"kind":"Name","value":"selectedAt"}},{"kind":"Field","name":{"kind":"Name","value":"lastVerifiedAt"}},{"kind":"Field","name":{"kind":"Name","value":"account"}},{"kind":"Field","name":{"kind":"Name","value":"capabilities"}},{"kind":"Field","name":{"kind":"Name","value":"credentialExpiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"reconnectReason"}}]}}]}}]} as unknown as DocumentNode<HostingDomainStatusQuery, HostingDomainStatusQueryVariables>;
export const PrepareHostingDomainDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"PrepareHostingDomain"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"HostingDomainInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"prepareHostingDomainConnection"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"reviewPath"}}]}}]}}]} as unknown as DocumentNode<PrepareHostingDomainMutation, PrepareHostingDomainMutationVariables>;
export const SelectHostingDomainZoneDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SelectHostingDomainZone"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"zone"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"selectHostingDomainZone"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"zone"},"value":{"kind":"Variable","name":{"kind":"Name","value":"zone"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"zone"}},{"kind":"Field","name":{"kind":"Name","value":"proposedZone"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"reviewPath"}},{"kind":"Field","name":{"kind":"Name","value":"selectedAt"}},{"kind":"Field","name":{"kind":"Name","value":"lastVerifiedAt"}},{"kind":"Field","name":{"kind":"Name","value":"account"}},{"kind":"Field","name":{"kind":"Name","value":"capabilities"}},{"kind":"Field","name":{"kind":"Name","value":"credentialExpiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"reconnectReason"}}]}}]}}]} as unknown as DocumentNode<SelectHostingDomainZoneMutation, SelectHostingDomainZoneMutationVariables>;
export const HostingApplicationWorkDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingApplicationWork"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"applicationId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"first"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationWork"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"applicationId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"applicationId"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"queuedAt"}},{"kind":"Field","name":{"kind":"Name","value":"endedAt"}},{"kind":"Field","name":{"kind":"Name","value":"actorName"}}]}},{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}}]}}]}}]}}]} as unknown as DocumentNode<HostingApplicationWorkQuery, HostingApplicationWorkQueryVariables>;
export const HostingComputePoliciesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingComputePolicies"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"devicePolicies"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"HostingComputePolicy"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"HostingComputePolicy"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DevicePolicy"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}},{"kind":"Field","name":{"kind":"Name","value":"memorySharePercent"}},{"kind":"Field","name":{"kind":"Name","value":"diskSharePercent"}},{"kind":"Field","name":{"kind":"Name","value":"quietHours"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"start"}},{"kind":"Field","name":{"kind":"Name","value":"end"}},{"kind":"Field","name":{"kind":"Name","value":"timeZone"}}]}},{"kind":"Field","name":{"kind":"Name","value":"mainsOnly"}},{"kind":"Field","name":{"kind":"Name","value":"idleOnly"}},{"kind":"Field","name":{"kind":"Name","value":"isDefault"}},{"kind":"Field","name":{"kind":"Name","value":"takesModelWork"}},{"kind":"Field","name":{"kind":"Name","value":"stopReason"}}]}}]} as unknown as DocumentNode<HostingComputePoliciesQuery, HostingComputePoliciesQueryVariables>;
export const HostingSetComputePolicyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingSetComputePolicy"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"DevicePolicyInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setDevicePolicy"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"HostingComputePolicy"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"HostingComputePolicy"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"DevicePolicy"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}},{"kind":"Field","name":{"kind":"Name","value":"memorySharePercent"}},{"kind":"Field","name":{"kind":"Name","value":"diskSharePercent"}},{"kind":"Field","name":{"kind":"Name","value":"quietHours"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"start"}},{"kind":"Field","name":{"kind":"Name","value":"end"}},{"kind":"Field","name":{"kind":"Name","value":"timeZone"}}]}},{"kind":"Field","name":{"kind":"Name","value":"mainsOnly"}},{"kind":"Field","name":{"kind":"Name","value":"idleOnly"}},{"kind":"Field","name":{"kind":"Name","value":"isDefault"}},{"kind":"Field","name":{"kind":"Name","value":"takesModelWork"}},{"kind":"Field","name":{"kind":"Name","value":"stopReason"}}]}}]} as unknown as DocumentNode<HostingSetComputePolicyMutation, HostingSetComputePolicyMutationVariables>;
export const HostingMachineToolsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingMachineTools"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"capabilities"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}},{"kind":"Field","name":{"kind":"Name","value":"foundAt"}},{"kind":"Field","name":{"kind":"Name","value":"tools"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"usable"}},{"kind":"Field","name":{"kind":"Name","value":"version"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}}]}}]}}]}}]} as unknown as DocumentNode<HostingMachineToolsQuery, HostingMachineToolsQueryVariables>;
export const HostingApplyRecoveryPageDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingApplyRecoveryPage"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"HostingApplyRecoveryInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hostingApplyRecovery"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"rows"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"operationId"}},{"kind":"Field","name":{"kind":"Name","value":"requestId"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"queuedAt"}},{"kind":"Field","name":{"kind":"Name","value":"source"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"failure"}},{"kind":"Field","name":{"kind":"Name","value":"observedHealth"}}]}},{"kind":"Field","name":{"kind":"Name","value":"nextCursor"}}]}}]}}]} as unknown as DocumentNode<HostingApplyRecoveryPageQuery, HostingApplyRecoveryPageQueryVariables>;
export const HostingQueueRemovalDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingQueueRemoval"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ApplicationRemoveInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"queueApplicationRemove"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"volumes"}},{"kind":"Field","name":{"kind":"Name","value":"images"}},{"kind":"Field","name":{"kind":"Name","value":"removed"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"count"}}]}},{"kind":"Field","name":{"kind":"Name","value":"networks"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"count"}}]}},{"kind":"Field","name":{"kind":"Name","value":"volumes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"count"}}]}},{"kind":"Field","name":{"kind":"Name","value":"images"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"count"}}]}}]}}]}}]}}]} as unknown as DocumentNode<HostingQueueRemovalMutation, HostingQueueRemovalMutationVariables>;
export const HostingRemovalStatusDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingRemovalStatus"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationRemove"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"volumes"}},{"kind":"Field","name":{"kind":"Name","value":"images"}},{"kind":"Field","name":{"kind":"Name","value":"removed"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"count"}}]}},{"kind":"Field","name":{"kind":"Name","value":"networks"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"count"}}]}},{"kind":"Field","name":{"kind":"Name","value":"volumes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"count"}}]}},{"kind":"Field","name":{"kind":"Name","value":"images"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"count"}}]}}]}}]}}]}}]} as unknown as DocumentNode<HostingRemovalStatusQuery, HostingRemovalStatusQueryVariables>;
export const HostingRemovalMembersDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingRemovalMembers"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containers"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"image"}},{"kind":"Field","name":{"kind":"Name","value":"managedApplicationId"}}]}}]}}]} as unknown as DocumentNode<HostingRemovalMembersQuery, HostingRemovalMembersQueryVariables>;
export const HostingRemovalRoutesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingRemovalRoutes"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"applicationId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationRoutes"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"applicationId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"applicationId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}}]}}]}}]} as unknown as DocumentNode<HostingRemovalRoutesQuery, HostingRemovalRoutesQueryVariables>;
export const HostingReviewDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingReview"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hostingReview"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"entryId"}},{"kind":"Field","name":{"kind":"Name","value":"entryName"}},{"kind":"Field","name":{"kind":"Name","value":"entryVersion"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"recipeRevision"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"blocker"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"needsOpenToNetwork"}},{"kind":"Field","name":{"kind":"Name","value":"jobId"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"jobState"}}]}}]}}]} as unknown as DocumentNode<HostingReviewQuery, HostingReviewQueryVariables>;
export const ApproveHostingReviewDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ApproveHostingReview"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"HostingApprovalInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"approveHostingRequest"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"entryId"}},{"kind":"Field","name":{"kind":"Name","value":"entryName"}},{"kind":"Field","name":{"kind":"Name","value":"entryVersion"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"recipeRevision"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"blocker"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"needsOpenToNetwork"}},{"kind":"Field","name":{"kind":"Name","value":"jobId"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"jobState"}}]}}]}}]} as unknown as DocumentNode<ApproveHostingReviewMutation, ApproveHostingReviewMutationVariables>;
export const HostingInstallObservationDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingInstallObservation"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationApply"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"health"}}]}}]}}]} as unknown as DocumentNode<HostingInstallObservationQuery, HostingInstallObservationQueryVariables>;
export const HostingRecordedApplicationSourceDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingRecordedApplicationSource"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"applicationId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationSource"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"applicationId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"applicationId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationId"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"branch"}},{"kind":"Field","name":{"kind":"Name","value":"commit"}},{"kind":"Field","name":{"kind":"Name","value":"follow"}},{"kind":"Field","name":{"kind":"Name","value":"pending"}},{"kind":"Field","name":{"kind":"Name","value":"held"}},{"kind":"Field","name":{"kind":"Name","value":"checkedAt"}},{"kind":"Field","name":{"kind":"Name","value":"problem"}}]}}]}}]} as unknown as DocumentNode<HostingRecordedApplicationSourceQuery, HostingRecordedApplicationSourceQueryVariables>;
export const HostingAppliedRepositorySourceDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingAppliedRepositorySource"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"applicationId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"applicationAppliedSource"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"applicationId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"applicationId"}}},{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"commit"}},{"kind":"Field","name":{"kind":"Name","value":"settledAt"}}]}}]}}]} as unknown as DocumentNode<HostingAppliedRepositorySourceQuery, HostingAppliedRepositorySourceQueryVariables>;
export const HostingVolumeDetailDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingVolumeDetail"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containerStorage"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"volumes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"driver"}},{"kind":"Field","name":{"kind":"Name","value":"size"}},{"kind":"Field","name":{"kind":"Name","value":"containerCount"}},{"kind":"Field","name":{"kind":"Name","value":"containers"}},{"kind":"Field","name":{"kind":"Name","value":"observedConsumers"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"containerId"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}}]}}]}}]} as unknown as DocumentNode<HostingVolumeDetailQuery, HostingVolumeDetailQueryVariables>;
export const DeviceThresholdMachineAlertsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"DeviceThresholdMachineAlerts"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"device"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deviceThresholdAlerts"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"device"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"metric"}},{"kind":"Field","name":{"kind":"Name","value":"thresholdBasisPoints"}},{"kind":"Field","name":{"kind":"Name","value":"muteUntil"}},{"kind":"Field","name":{"kind":"Name","value":"deliveryMuted"}},{"kind":"Field","name":{"kind":"Name","value":"incident"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"openedWindowEnd"}}]}},{"kind":"Field","name":{"kind":"Name","value":"evidence"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"windowEnd"}},{"kind":"Field","name":{"kind":"Name","value":"observedAt"}},{"kind":"Field","name":{"kind":"Name","value":"expectedSlots"}},{"kind":"Field","name":{"kind":"Name","value":"observedSlots"}},{"kind":"Field","name":{"kind":"Name","value":"minuteMeansPercent"}}]}}]}}]}}]} as unknown as DocumentNode<DeviceThresholdMachineAlertsQuery, DeviceThresholdMachineAlertsQueryVariables>;
export const DeviceThresholdRequestReviewDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"DeviceThresholdRequestReview"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deviceThresholdReview"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"requestId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"request"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"ruleId"}},{"kind":"Field","name":{"kind":"Name","value":"ruleRevision"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"operation"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"metric"}},{"kind":"Field","name":{"kind":"Name","value":"previousThresholdBasisPoints"}},{"kind":"Field","name":{"kind":"Name","value":"proposedThresholdBasisPoints"}},{"kind":"Field","name":{"kind":"Name","value":"previousMuteUntil"}},{"kind":"Field","name":{"kind":"Name","value":"proposedMuteUntil"}},{"kind":"Field","name":{"kind":"Name","value":"destinationIds"}},{"kind":"Field","name":{"kind":"Name","value":"approvalIntent"}}]}}]}}]} as unknown as DocumentNode<DeviceThresholdRequestReviewQuery, DeviceThresholdRequestReviewQueryVariables>;
export const DeviceThresholdApprovalForReviewDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"DeviceThresholdApprovalForReview"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"revision"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"intent"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"approveDeviceThresholdChange"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"requestId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"expectedRevision"},"value":{"kind":"Variable","name":{"kind":"Name","value":"revision"}}},{"kind":"Argument","name":{"kind":"Name","value":"approvalIntent"},"value":{"kind":"Variable","name":{"kind":"Name","value":"intent"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"ruleId"}},{"kind":"Field","name":{"kind":"Name","value":"ruleRevision"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"operation"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}}]}}]}}]} as unknown as DocumentNode<DeviceThresholdApprovalForReviewMutation, DeviceThresholdApprovalForReviewMutationVariables>;
export const LinkDevicesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"LinkDevices"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"linkDevices"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"key"}},{"kind":"Field","name":{"kind":"Name","value":"fingerprint"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"relay"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"streams"}}]}}]}}]} as unknown as DocumentNode<LinkDevicesQuery, LinkDevicesQueryVariables>;
export const LinkRelayDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"LinkRelay"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"linkRelay"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"relay"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"nodes"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}}]}},{"kind":"Field","name":{"kind":"Name","value":"next"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"nodes"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}}]}},{"kind":"Field","name":{"kind":"Name","value":"moveStartedAt"}}]}}]}}]} as unknown as DocumentNode<LinkRelayQuery, LinkRelayQueryVariables>;
export const CreateLinkInviteDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CreateLinkInvite"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"name"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"createLinkInvite"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"name"},"value":{"kind":"Variable","name":{"kind":"Name","value":"name"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"invite"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}}]}}]}}]} as unknown as DocumentNode<CreateLinkInviteMutation, CreateLinkInviteMutationVariables>;
export const RevokeLinkDeviceDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"RevokeLinkDevice"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"key"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"revokeLinkDevice"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"key"},"value":{"kind":"Variable","name":{"kind":"Name","value":"key"}}}]}]}}]} as unknown as DocumentNode<RevokeLinkDeviceMutation, RevokeLinkDeviceMutationVariables>;
export const DeviceMetricsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"DeviceMetrics"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"range"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"MetricRange"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"metricsSource"}},{"kind":"Field","name":{"kind":"Name","value":"gpus"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"index"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"vendor"}},{"kind":"Field","name":{"kind":"Name","value":"hasVram"}}]}},{"kind":"Field","name":{"kind":"Name","value":"batteries"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"state"}}]}},{"kind":"Field","name":{"kind":"Name","value":"readings"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"cpuPercent"}},{"kind":"Field","name":{"kind":"Name","value":"memoryPercent"}},{"kind":"Field","name":{"kind":"Name","value":"diskPercent"}},{"kind":"Field","name":{"kind":"Name","value":"diskMount"}},{"kind":"Field","name":{"kind":"Name","value":"otherDrives"}},{"kind":"Field","name":{"kind":"Name","value":"vramPercent"}},{"kind":"Field","name":{"kind":"Name","value":"vramGpu"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"index"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"vendor"}},{"kind":"Field","name":{"kind":"Name","value":"hasVram"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"storage"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"drives"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"sizeBytes"}},{"kind":"Field","name":{"kind":"Name","value":"mounted"}},{"kind":"Field","name":{"kind":"Name","value":"mounts"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"usedBytes"}},{"kind":"Field","name":{"kind":"Name","value":"sizeBytes"}},{"kind":"Field","name":{"kind":"Name","value":"percent"}}]}},{"kind":"Field","name":{"kind":"Name","value":"readBps"}},{"kind":"Field","name":{"kind":"Name","value":"writeBps"}},{"kind":"Field","name":{"kind":"Name","value":"busyPercent"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"metrics"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"range"},"value":{"kind":"Variable","name":{"kind":"Name","value":"range"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"gpuIndex"}},{"kind":"Field","name":{"kind":"Name","value":"points"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"value"}},{"kind":"Field","name":{"kind":"Name","value":"min"}},{"kind":"Field","name":{"kind":"Name","value":"max"}}]}}]}}]}}]}}]} as unknown as DocumentNode<DeviceMetricsQuery, DeviceMetricsQueryVariables>;
export const MetricsAddedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"subscription","name":{"kind":"Name","value":"MetricsAdded"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"metricsAdded"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"samples"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"value"}}]}},{"kind":"Field","name":{"kind":"Name","value":"readings"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"cpuPercent"}},{"kind":"Field","name":{"kind":"Name","value":"memoryPercent"}},{"kind":"Field","name":{"kind":"Name","value":"diskPercent"}},{"kind":"Field","name":{"kind":"Name","value":"diskMount"}},{"kind":"Field","name":{"kind":"Name","value":"otherDrives"}},{"kind":"Field","name":{"kind":"Name","value":"vramPercent"}},{"kind":"Field","name":{"kind":"Name","value":"vramGpu"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"index"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"vendor"}},{"kind":"Field","name":{"kind":"Name","value":"hasVram"}}]}}]}}]}}]}}]} as unknown as DocumentNode<MetricsAddedSubscription, MetricsAddedSubscriptionVariables>;
export const DaemonStatusDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"DaemonStatus"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"metricsSource"}},{"kind":"Field","name":{"kind":"Name","value":"metricsStale"}},{"kind":"Field","name":{"kind":"Name","value":"daemonVersion"}}]}}]}}]} as unknown as DocumentNode<DaemonStatusQuery, DaemonStatusQueryVariables>;
export const EnrolDaemonDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"EnrolDaemon"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"enrolDaemon"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"code"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}}]}}]}}]} as unknown as DocumentNode<EnrolDaemonMutation, EnrolDaemonMutationVariables>;
export const RevokeDaemonTokenDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"RevokeDaemonToken"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"revokeDaemonToken"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"metricsSource"}},{"kind":"Field","name":{"kind":"Name","value":"metricsStale"}},{"kind":"Field","name":{"kind":"Name","value":"daemonVersion"}}]}}]}}]} as unknown as DocumentNode<RevokeDaemonTokenMutation, RevokeDaemonTokenMutationVariables>;
export const SetDaemonNeedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SetDaemonNeed"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"need"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"DaemonNeed"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setDaemonNeed"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"need"},"value":{"kind":"Variable","name":{"kind":"Name","value":"need"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"daemonNeed"}}]}}]}}]} as unknown as DocumentNode<SetDaemonNeedMutation, SetDaemonNeedMutationVariables>;
export const BatteryChargesAddedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"subscription","name":{"kind":"Name","value":"BatteryChargesAdded"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"metricsAdded"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"NullValue"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"samples"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"value"}}]}}]}}]}}]} as unknown as DocumentNode<BatteryChargesAddedSubscription, BatteryChargesAddedSubscriptionVariables>;
export const ContainerSamplesAddedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"subscription","name":{"kind":"Name","value":"ContainerSamplesAdded"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"metricsAdded"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"samples"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"value"}}]}}]}}]}}]} as unknown as DocumentNode<ContainerSamplesAddedSubscription, ContainerSamplesAddedSubscriptionVariables>;
export const HostingModelCopiesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingModelCopies"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"modelCopies"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CopyFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CopyFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ModelCopy"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"origin"}},{"kind":"Field","name":{"kind":"Name","value":"format"}},{"kind":"Field","name":{"kind":"Name","value":"quantisation"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"sizeBytes"}},{"kind":"Field","name":{"kind":"Name","value":"fileCount"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"progress"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"bytes"}},{"kind":"Field","name":{"kind":"Name","value":"totalBytes"}},{"kind":"Field","name":{"kind":"Name","value":"bytesPerSecond"}},{"kind":"Field","name":{"kind":"Name","value":"secondsLeft"}}]}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"load"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"idleSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"pinned"}},{"kind":"Field","name":{"kind":"Name","value":"readAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}}]} as unknown as DocumentNode<HostingModelCopiesQuery, HostingModelCopiesQueryVariables>;
export const ModelPullChoicesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ModelPullChoices"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"devicePolicies"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"takesModelWork"}},{"kind":"Field","name":{"kind":"Name","value":"stopReason"}}]}},{"kind":"Field","name":{"kind":"Name","value":"libraryModels"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"variants"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"sizeBytes"}}]}}]}}]}}]} as unknown as DocumentNode<ModelPullChoicesQuery, ModelPullChoicesQueryVariables>;
export const HostingPullModelDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingPullModel"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"model"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pullModel"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"model"},"value":{"kind":"Variable","name":{"kind":"Name","value":"model"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CopyFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CopyFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ModelCopy"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"origin"}},{"kind":"Field","name":{"kind":"Name","value":"format"}},{"kind":"Field","name":{"kind":"Name","value":"quantisation"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"sizeBytes"}},{"kind":"Field","name":{"kind":"Name","value":"fileCount"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"progress"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"bytes"}},{"kind":"Field","name":{"kind":"Name","value":"totalBytes"}},{"kind":"Field","name":{"kind":"Name","value":"bytesPerSecond"}},{"kind":"Field","name":{"kind":"Name","value":"secondsLeft"}}]}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"load"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"idleSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"pinned"}},{"kind":"Field","name":{"kind":"Name","value":"readAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}}]} as unknown as DocumentNode<HostingPullModelMutation, HostingPullModelMutationVariables>;
export const HostingRemoveModelCopyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingRemoveModelCopy"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"removeModelCopy"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CopyFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CopyFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ModelCopy"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"origin"}},{"kind":"Field","name":{"kind":"Name","value":"format"}},{"kind":"Field","name":{"kind":"Name","value":"quantisation"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"sizeBytes"}},{"kind":"Field","name":{"kind":"Name","value":"fileCount"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"progress"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"bytes"}},{"kind":"Field","name":{"kind":"Name","value":"totalBytes"}},{"kind":"Field","name":{"kind":"Name","value":"bytesPerSecond"}},{"kind":"Field","name":{"kind":"Name","value":"secondsLeft"}}]}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"load"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"idleSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"pinned"}},{"kind":"Field","name":{"kind":"Name","value":"readAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}}]} as unknown as DocumentNode<HostingRemoveModelCopyMutation, HostingRemoveModelCopyMutationVariables>;
export const HostingModelKeepJobDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingModelKeepJob"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"job"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"job"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"type"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"endedAt"}}]}}]}}]}}]} as unknown as DocumentNode<HostingModelKeepJobQuery, HostingModelKeepJobQueryVariables>;
export const HostingKeepModelCopyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingKeepModelCopy"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"keep"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ModelKeepInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"keepModelCopy"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"keep"},"value":{"kind":"Variable","name":{"kind":"Name","value":"keep"}}}]}]}}]} as unknown as DocumentNode<HostingKeepModelCopyMutation, HostingKeepModelCopyMutationVariables>;
export const HostingFoundModelsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingFoundModels"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"foundModels"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"found"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"tool"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"format"}},{"kind":"Field","name":{"kind":"Name","value":"fileCount"}},{"kind":"Field","name":{"kind":"Name","value":"sizeBytes"}},{"kind":"Field","name":{"kind":"Name","value":"usable"}},{"kind":"Field","name":{"kind":"Name","value":"readAt"}}]}}]}}]} as unknown as DocumentNode<HostingFoundModelsQuery, HostingFoundModelsQueryVariables>;
export const HostingFindModelsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingFindModels"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"findModels"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}]}]}}]} as unknown as DocumentNode<HostingFindModelsMutation, HostingFindModelsMutationVariables>;
export const HostingModelScanTargetsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingModelScanTargets"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"devicePolicies"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"stopReason"}}]}}]}}]} as unknown as DocumentNode<HostingModelScanTargetsQuery, HostingModelScanTargetsQueryVariables>;
export const HostingModelScanDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingModelScan"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"job"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"job"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"type"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"endedAt"}}]}}]}}]}}]} as unknown as DocumentNode<HostingModelScanQuery, HostingModelScanQueryVariables>;
export const HostingUseFoundModelDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingUseFoundModel"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"found"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"useFoundModel"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"found"},"value":{"kind":"Variable","name":{"kind":"Name","value":"found"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CopyFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CopyFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ModelCopy"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"origin"}},{"kind":"Field","name":{"kind":"Name","value":"format"}},{"kind":"Field","name":{"kind":"Name","value":"quantisation"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"sizeBytes"}},{"kind":"Field","name":{"kind":"Name","value":"fileCount"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"progress"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"bytes"}},{"kind":"Field","name":{"kind":"Name","value":"totalBytes"}},{"kind":"Field","name":{"kind":"Name","value":"bytesPerSecond"}},{"kind":"Field","name":{"kind":"Name","value":"secondsLeft"}}]}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"load"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"idleSeconds"}},{"kind":"Field","name":{"kind":"Name","value":"pinned"}},{"kind":"Field","name":{"kind":"Name","value":"readAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}}]} as unknown as DocumentNode<HostingUseFoundModelMutation, HostingUseFoundModelMutationVariables>;
export const HostingValidateModelCopyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingValidateModelCopy"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"validateModelCopy"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}}]}}]}}]} as unknown as DocumentNode<HostingValidateModelCopyMutation, HostingValidateModelCopyMutationVariables>;
export const HostingModelCombinationsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingModelCombinations"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"modelCombinations"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"copyId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"runtime"}},{"kind":"Field","name":{"kind":"Name","value":"version"}},{"kind":"Field","name":{"kind":"Name","value":"backend"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"validatedAt"}}]}}]}}]} as unknown as DocumentNode<HostingModelCombinationsQuery, HostingModelCombinationsQueryVariables>;
export const HostingModelHubSearchDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingModelHubSearch"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"text"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"scope"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ModelHubScope"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"sort"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ModelHubSort"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"first"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"modelHubSearch"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"text"},"value":{"kind":"Variable","name":{"kind":"Name","value":"text"}}},{"kind":"Argument","name":{"kind":"Name","value":"scope"},"value":{"kind":"Variable","name":{"kind":"Name","value":"scope"}}},{"kind":"Argument","name":{"kind":"Name","value":"sort"},"value":{"kind":"Variable","name":{"kind":"Name","value":"sort"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"organisation"}},{"kind":"Field","name":{"kind":"Name","value":"approved"}},{"kind":"Field","name":{"kind":"Name","value":"featured"}},{"kind":"Field","name":{"kind":"Name","value":"formats"}},{"kind":"Field","name":{"kind":"Name","value":"downloads"}},{"kind":"Field","name":{"kind":"Name","value":"likes"}},{"kind":"Field","name":{"kind":"Name","value":"task"}},{"kind":"Field","name":{"kind":"Name","value":"baseModel"}},{"kind":"Field","name":{"kind":"Name","value":"licence"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"readAt"}},{"kind":"Field","name":{"kind":"Name","value":"organisationsLeftOut"}}]}}]}}]} as unknown as DocumentNode<HostingModelHubSearchQuery, HostingModelHubSearchQueryVariables>;
export const HostingModelHubSettingsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingModelHubSettings"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"featuredModelRepositories"}},{"kind":"Field","name":{"kind":"Name","value":"modelHubCommunitySearch"}},{"kind":"Field","name":{"kind":"Name","value":"libraryModels"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"sourceRepositories"}}]}}]}}]} as unknown as DocumentNode<HostingModelHubSettingsQuery, HostingModelHubSettingsQueryVariables>;
export const HostingModelSourcePolicyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingModelSourcePolicy"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"approvedModelSources"}},{"kind":"Field","name":{"kind":"Name","value":"modelPublisherApproval"}}]}}]} as unknown as DocumentNode<HostingModelSourcePolicyQuery, HostingModelSourcePolicyQueryVariables>;
export const HostingSetModelHubCommunityDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingSetModelHubCommunity"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"on"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setModelHubCommunitySearch"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"on"},"value":{"kind":"Variable","name":{"kind":"Name","value":"on"}}}]}]}}]} as unknown as DocumentNode<HostingSetModelHubCommunityMutation, HostingSetModelHubCommunityMutationVariables>;
export const HostingAddLibraryModelDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"HostingAddLibraryModel"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"repository"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"confirmUntrusted"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"name"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"addLibraryModel"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"repository"},"value":{"kind":"Variable","name":{"kind":"Name","value":"repository"}}},{"kind":"Argument","name":{"kind":"Name","value":"confirmUntrusted"},"value":{"kind":"Variable","name":{"kind":"Name","value":"confirmUntrusted"}}},{"kind":"Argument","name":{"kind":"Name","value":"name"},"value":{"kind":"Variable","name":{"kind":"Name","value":"name"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}}]} as unknown as DocumentNode<HostingAddLibraryModelMutation, HostingAddLibraryModelMutationVariables>;
export const HostingLibraryDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingLibrary"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"libraryModels"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"family"}},{"kind":"Field","name":{"kind":"Name","value":"parameterCount"}},{"kind":"Field","name":{"kind":"Name","value":"contextLength"}},{"kind":"Field","name":{"kind":"Name","value":"capabilities"}},{"kind":"Field","name":{"kind":"Name","value":"licence"}},{"kind":"Field","name":{"kind":"Name","value":"publisher"}},{"kind":"Field","name":{"kind":"Name","value":"aliases"}},{"kind":"Field","name":{"kind":"Name","value":"variants"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"tag"}},{"kind":"Field","name":{"kind":"Name","value":"format"}},{"kind":"Field","name":{"kind":"Name","value":"quantisation"}},{"kind":"Field","name":{"kind":"Name","value":"sizeBytes"}}]}}]}}]}}]} as unknown as DocumentNode<HostingLibraryQuery, HostingLibraryQueryVariables>;
export const HostingLibraryModelDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingLibraryModel"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"name"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"libraryModel"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"name"},"value":{"kind":"Variable","name":{"kind":"Name","value":"name"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"variants"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"sourceRepository"}},{"kind":"Field","name":{"kind":"Name","value":"revision"}},{"kind":"Field","name":{"kind":"Name","value":"files"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"sizeBytes"}},{"kind":"Field","name":{"kind":"Name","value":"sha256"}}]}}]}}]}}]}}]} as unknown as DocumentNode<HostingLibraryModelQuery, HostingLibraryModelQueryVariables>;
export const HostingModelFitsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingModelFits"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"model"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"filter"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"ModelFitFilter"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"modelFits"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"model"},"value":{"kind":"Variable","name":{"kind":"Name","value":"model"}}},{"kind":"Argument","name":{"kind":"Name","value":"filter"},"value":{"kind":"Variable","name":{"kind":"Name","value":"filter"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"variant"}},{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"place"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"placement"}},{"kind":"Field","name":{"kind":"Name","value":"backend"}},{"kind":"Field","name":{"kind":"Name","value":"contextTokens"}},{"kind":"Field","name":{"kind":"Name","value":"largestContext"}},{"kind":"Field","name":{"kind":"Name","value":"sizeBytes"}},{"kind":"Field","name":{"kind":"Name","value":"neededBytes"}},{"kind":"Field","name":{"kind":"Name","value":"usableBytes"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}}]}}]}}]} as unknown as DocumentNode<HostingModelFitsQuery, HostingModelFitsQueryVariables>;
export const HostingModelEndpointMachinesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingModelEndpointMachines"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"devicePolicies"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}}]}}]} as unknown as DocumentNode<HostingModelEndpointMachinesQuery, HostingModelEndpointMachinesQueryVariables>;
export const HostingModelEndpointDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"HostingModelEndpoint"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"device"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"target"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"device"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"os"}}]}},{"kind":"Field","name":{"kind":"Name","value":"libraryModel"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"name"},"value":{"kind":"Variable","name":{"kind":"Name","value":"target"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"aliases"}},{"kind":"Field","name":{"kind":"Name","value":"variants"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"tag"}},{"kind":"Field","name":{"kind":"Name","value":"address"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"modelAddressModels"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"anima"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"alias"}},{"kind":"Field","name":{"kind":"Name","value":"variants"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"tag"}},{"kind":"Field","name":{"kind":"Name","value":"copies"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}},{"kind":"Field","name":{"kind":"Name","value":"load"}}]}}]}}]}}]}}]}}]} as unknown as DocumentNode<HostingModelEndpointQuery, HostingModelEndpointQueryVariables>;
export const PhoneCodeAttentionDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"PhoneCodeAttention"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"agentThreads"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"state"},"value":{"kind":"StringValue","value":"needs_you","block":false}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"10"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}}]}}]}}]} as unknown as DocumentNode<PhoneCodeAttentionQuery, PhoneCodeAttentionQueryVariables>;
export const NotificationChannelsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"NotificationChannels"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"notificationChannels"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"NotificationChannelFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"DeliveryFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Delivery"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"channelId"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"ok"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"code"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"NotificationChannelFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"NotificationChannel"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"onByDefault"}},{"kind":"Field","name":{"kind":"Name","value":"settings"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebhookSettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"origin"}},{"kind":"Field","name":{"kind":"Name","value":"method"}},{"kind":"Field","name":{"kind":"Name","value":"headerNames"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"NtfySettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"server"}},{"kind":"Field","name":{"kind":"Name","value":"priority"}},{"kind":"Field","name":{"kind":"Name","value":"tokenStored"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"EmailSettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"host"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"security"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"from"}},{"kind":"Field","name":{"kind":"Name","value":"to"}},{"kind":"Field","name":{"kind":"Name","value":"passwordStored"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AppriseSettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"server"}},{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"template"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"body"}}]}},{"kind":"Field","name":{"kind":"Name","value":"lastDelivery"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"DeliveryFields"}}]}}]}}]} as unknown as DocumentNode<NotificationChannelsQuery, NotificationChannelsQueryVariables>;
export const NotificationSettingsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"NotificationSettings"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"notificationSettings"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"NotificationSettingsFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"NotificationSettingsFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"NotificationSettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"certificateDays"}},{"kind":"Field","name":{"kind":"Name","value":"template"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"body"}}]}},{"kind":"Field","name":{"kind":"Name","value":"placeholders"}}]}}]} as unknown as DocumentNode<NotificationSettingsQuery, NotificationSettingsQueryVariables>;
export const CreateNotificationChannelDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CreateNotificationChannel"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"NotificationChannelInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"createNotificationChannel"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"NotificationChannelFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"DeliveryFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Delivery"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"channelId"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"ok"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"code"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"NotificationChannelFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"NotificationChannel"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"onByDefault"}},{"kind":"Field","name":{"kind":"Name","value":"settings"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebhookSettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"origin"}},{"kind":"Field","name":{"kind":"Name","value":"method"}},{"kind":"Field","name":{"kind":"Name","value":"headerNames"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"NtfySettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"server"}},{"kind":"Field","name":{"kind":"Name","value":"priority"}},{"kind":"Field","name":{"kind":"Name","value":"tokenStored"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"EmailSettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"host"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"security"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"from"}},{"kind":"Field","name":{"kind":"Name","value":"to"}},{"kind":"Field","name":{"kind":"Name","value":"passwordStored"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AppriseSettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"server"}},{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"template"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"body"}}]}},{"kind":"Field","name":{"kind":"Name","value":"lastDelivery"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"DeliveryFields"}}]}}]}}]} as unknown as DocumentNode<CreateNotificationChannelMutation, CreateNotificationChannelMutationVariables>;
export const UpdateNotificationChannelDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"UpdateNotificationChannel"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"NotificationChannelInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"updateNotificationChannel"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"NotificationChannelFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"DeliveryFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Delivery"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"channelId"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"ok"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"code"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"NotificationChannelFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"NotificationChannel"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"onByDefault"}},{"kind":"Field","name":{"kind":"Name","value":"settings"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"__typename"}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebhookSettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"origin"}},{"kind":"Field","name":{"kind":"Name","value":"method"}},{"kind":"Field","name":{"kind":"Name","value":"headerNames"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"NtfySettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"server"}},{"kind":"Field","name":{"kind":"Name","value":"priority"}},{"kind":"Field","name":{"kind":"Name","value":"tokenStored"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"EmailSettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"host"}},{"kind":"Field","name":{"kind":"Name","value":"port"}},{"kind":"Field","name":{"kind":"Name","value":"security"}},{"kind":"Field","name":{"kind":"Name","value":"username"}},{"kind":"Field","name":{"kind":"Name","value":"from"}},{"kind":"Field","name":{"kind":"Name","value":"to"}},{"kind":"Field","name":{"kind":"Name","value":"passwordStored"}}]}},{"kind":"InlineFragment","typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"AppriseSettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"server"}},{"kind":"Field","name":{"kind":"Name","value":"mode"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"template"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"body"}}]}},{"kind":"Field","name":{"kind":"Name","value":"lastDelivery"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"DeliveryFields"}}]}}]}}]} as unknown as DocumentNode<UpdateNotificationChannelMutation, UpdateNotificationChannelMutationVariables>;
export const DeleteNotificationChannelDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"DeleteNotificationChannel"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deleteNotificationChannel"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}]}]}}]} as unknown as DocumentNode<DeleteNotificationChannelMutation, DeleteNotificationChannelMutationVariables>;
export const SendTestNotificationDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SendTestNotification"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sendTestNotification"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"DeliveryFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"DeliveryFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Delivery"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"channelId"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"ok"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"code"}}]}}]} as unknown as DocumentNode<SendTestNotificationMutation, SendTestNotificationMutationVariables>;
export const SetNotificationSettingsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SetNotificationSettings"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"NotificationSettingsInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setNotificationSettings"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"NotificationSettingsFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"NotificationSettingsFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"NotificationSettings"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"certificateDays"}},{"kind":"Field","name":{"kind":"Name","value":"template"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"body"}}]}},{"kind":"Field","name":{"kind":"Name","value":"placeholders"}}]}}]} as unknown as DocumentNode<SetNotificationSettingsMutation, SetNotificationSettingsMutationVariables>;
export const DeviceOsUpdateStatusDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"DeviceOsUpdateStatus"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deviceOsUpdate"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}]}]}}]} as unknown as DocumentNode<DeviceOsUpdateStatusQuery, DeviceOsUpdateStatusQueryVariables>;
export const DeviceOsUpdateRequestDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"DeviceOsUpdateRequest"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"action"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"OsUpdateAction"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"confirmed"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"reviewRevision"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"requestDeviceOsUpdate"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"ObjectValue","fields":[{"kind":"ObjectField","name":{"kind":"Name","value":"action"},"value":{"kind":"Variable","name":{"kind":"Name","value":"action"}}},{"kind":"ObjectField","name":{"kind":"Name","value":"confirmed"},"value":{"kind":"Variable","name":{"kind":"Name","value":"confirmed"}}},{"kind":"ObjectField","name":{"kind":"Name","value":"reviewRevision"},"value":{"kind":"Variable","name":{"kind":"Name","value":"reviewRevision"}}}]}}]}]}}]} as unknown as DocumentNode<DeviceOsUpdateRequestMutation, DeviceOsUpdateRequestMutationVariables>;
export const ProjectsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Projects"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"leftOut"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"first"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"browse"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"ProjectBrowse"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"projects"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"leftOut"},"value":{"kind":"Variable","name":{"kind":"Name","value":"leftOut"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}},{"kind":"Argument","name":{"kind":"Name","value":"browse"},"value":{"kind":"Variable","name":{"kind":"Name","value":"browse"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"languages"}},{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ProjectFields"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"PreviewSizes"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ResourceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ProjectResource"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"foundAt"}},{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"evidence"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sign"}},{"kind":"Field","name":{"kind":"Name","value":"path"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ProjectFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Project"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"slug"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"subjectKey"}},{"kind":"Field","name":{"kind":"Name","value":"syncedAt"}},{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"fullName"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"defaultBranch"}},{"kind":"Field","name":{"kind":"Name","value":"private"}},{"kind":"Field","name":{"kind":"Name","value":"archived"}},{"kind":"Field","name":{"kind":"Name","value":"fork"}},{"kind":"Field","name":{"kind":"Name","value":"description"}},{"kind":"Field","name":{"kind":"Name","value":"leftOut"}},{"kind":"Field","name":{"kind":"Name","value":"gone"}},{"kind":"Field","name":{"kind":"Name","value":"primaryLanguage"}},{"kind":"Field","name":{"kind":"Name","value":"stars"}},{"kind":"Field","name":{"kind":"Name","value":"sizeKib"}},{"kind":"Field","name":{"kind":"Name","value":"lastCommitAt"}},{"kind":"Field","name":{"kind":"Name","value":"commitCount"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"resources"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ResourceFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"PreviewSizes"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Project"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"preview"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"mediaType"}},{"kind":"Field","name":{"kind":"Name","value":"byteSize"}}]}}]}}]}}]} as unknown as DocumentNode<ProjectsQuery, ProjectsQueryVariables>;
export const ProjectsPlainDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ProjectsPlain"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"leftOut"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"first"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"browse"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"ProjectBrowse"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"projects"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"leftOut"},"value":{"kind":"Variable","name":{"kind":"Name","value":"leftOut"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}},{"kind":"Argument","name":{"kind":"Name","value":"browse"},"value":{"kind":"Variable","name":{"kind":"Name","value":"browse"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"languages"}},{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ProjectFields"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ResourceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ProjectResource"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"foundAt"}},{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"evidence"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sign"}},{"kind":"Field","name":{"kind":"Name","value":"path"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ProjectFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Project"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"slug"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"subjectKey"}},{"kind":"Field","name":{"kind":"Name","value":"syncedAt"}},{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"fullName"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"defaultBranch"}},{"kind":"Field","name":{"kind":"Name","value":"private"}},{"kind":"Field","name":{"kind":"Name","value":"archived"}},{"kind":"Field","name":{"kind":"Name","value":"fork"}},{"kind":"Field","name":{"kind":"Name","value":"description"}},{"kind":"Field","name":{"kind":"Name","value":"leftOut"}},{"kind":"Field","name":{"kind":"Name","value":"gone"}},{"kind":"Field","name":{"kind":"Name","value":"primaryLanguage"}},{"kind":"Field","name":{"kind":"Name","value":"stars"}},{"kind":"Field","name":{"kind":"Name","value":"sizeKib"}},{"kind":"Field","name":{"kind":"Name","value":"lastCommitAt"}},{"kind":"Field","name":{"kind":"Name","value":"commitCount"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"resources"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ResourceFields"}}]}}]}}]} as unknown as DocumentNode<ProjectsPlainQuery, ProjectsPlainQueryVariables>;
export const ProjectDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Project"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"slug"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"project"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"slug"},"value":{"kind":"Variable","name":{"kind":"Name","value":"slug"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ProjectFields"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"PreviewSizes"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ResourceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ProjectResource"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"foundAt"}},{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"evidence"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sign"}},{"kind":"Field","name":{"kind":"Name","value":"path"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ProjectFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Project"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"slug"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"subjectKey"}},{"kind":"Field","name":{"kind":"Name","value":"syncedAt"}},{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"fullName"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"defaultBranch"}},{"kind":"Field","name":{"kind":"Name","value":"private"}},{"kind":"Field","name":{"kind":"Name","value":"archived"}},{"kind":"Field","name":{"kind":"Name","value":"fork"}},{"kind":"Field","name":{"kind":"Name","value":"description"}},{"kind":"Field","name":{"kind":"Name","value":"leftOut"}},{"kind":"Field","name":{"kind":"Name","value":"gone"}},{"kind":"Field","name":{"kind":"Name","value":"primaryLanguage"}},{"kind":"Field","name":{"kind":"Name","value":"stars"}},{"kind":"Field","name":{"kind":"Name","value":"sizeKib"}},{"kind":"Field","name":{"kind":"Name","value":"lastCommitAt"}},{"kind":"Field","name":{"kind":"Name","value":"commitCount"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"resources"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ResourceFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"PreviewSizes"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Project"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"preview"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"mediaType"}},{"kind":"Field","name":{"kind":"Name","value":"byteSize"}}]}}]}}]}}]} as unknown as DocumentNode<ProjectQuery, ProjectQueryVariables>;
export const ProjectPlainDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ProjectPlain"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"slug"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"project"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"slug"},"value":{"kind":"Variable","name":{"kind":"Name","value":"slug"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ProjectFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ResourceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ProjectResource"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"foundAt"}},{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"evidence"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sign"}},{"kind":"Field","name":{"kind":"Name","value":"path"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ProjectFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Project"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"slug"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"subjectKey"}},{"kind":"Field","name":{"kind":"Name","value":"syncedAt"}},{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"fullName"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"defaultBranch"}},{"kind":"Field","name":{"kind":"Name","value":"private"}},{"kind":"Field","name":{"kind":"Name","value":"archived"}},{"kind":"Field","name":{"kind":"Name","value":"fork"}},{"kind":"Field","name":{"kind":"Name","value":"description"}},{"kind":"Field","name":{"kind":"Name","value":"leftOut"}},{"kind":"Field","name":{"kind":"Name","value":"gone"}},{"kind":"Field","name":{"kind":"Name","value":"primaryLanguage"}},{"kind":"Field","name":{"kind":"Name","value":"stars"}},{"kind":"Field","name":{"kind":"Name","value":"sizeKib"}},{"kind":"Field","name":{"kind":"Name","value":"lastCommitAt"}},{"kind":"Field","name":{"kind":"Name","value":"commitCount"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"resources"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ResourceFields"}}]}}]}}]} as unknown as DocumentNode<ProjectPlainQuery, ProjectPlainQueryVariables>;
export const ProjectPreviewDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ProjectPreview"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"slug"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"project"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"slug"},"value":{"kind":"Variable","name":{"kind":"Name","value":"slug"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"preview"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"mediaType"}},{"kind":"Field","name":{"kind":"Name","value":"data"}}]}}]}}]}}]}}]} as unknown as DocumentNode<ProjectPreviewQuery, ProjectPreviewQueryVariables>;
export const LeaveOutRepositoryDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"LeaveOutRepository"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"leaveOutRepository"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ProjectFields"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"PreviewSizes"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ResourceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ProjectResource"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"foundAt"}},{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"evidence"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sign"}},{"kind":"Field","name":{"kind":"Name","value":"path"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ProjectFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Project"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"slug"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"subjectKey"}},{"kind":"Field","name":{"kind":"Name","value":"syncedAt"}},{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"fullName"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"defaultBranch"}},{"kind":"Field","name":{"kind":"Name","value":"private"}},{"kind":"Field","name":{"kind":"Name","value":"archived"}},{"kind":"Field","name":{"kind":"Name","value":"fork"}},{"kind":"Field","name":{"kind":"Name","value":"description"}},{"kind":"Field","name":{"kind":"Name","value":"leftOut"}},{"kind":"Field","name":{"kind":"Name","value":"gone"}},{"kind":"Field","name":{"kind":"Name","value":"primaryLanguage"}},{"kind":"Field","name":{"kind":"Name","value":"stars"}},{"kind":"Field","name":{"kind":"Name","value":"sizeKib"}},{"kind":"Field","name":{"kind":"Name","value":"lastCommitAt"}},{"kind":"Field","name":{"kind":"Name","value":"commitCount"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"resources"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ResourceFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"PreviewSizes"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Project"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"preview"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"mediaType"}},{"kind":"Field","name":{"kind":"Name","value":"byteSize"}}]}}]}}]}}]} as unknown as DocumentNode<LeaveOutRepositoryMutation, LeaveOutRepositoryMutationVariables>;
export const LeaveOutRepositoryPlainDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"LeaveOutRepositoryPlain"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"leaveOutRepository"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ProjectFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ResourceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ProjectResource"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"foundAt"}},{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"evidence"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sign"}},{"kind":"Field","name":{"kind":"Name","value":"path"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ProjectFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Project"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"slug"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"subjectKey"}},{"kind":"Field","name":{"kind":"Name","value":"syncedAt"}},{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"fullName"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"defaultBranch"}},{"kind":"Field","name":{"kind":"Name","value":"private"}},{"kind":"Field","name":{"kind":"Name","value":"archived"}},{"kind":"Field","name":{"kind":"Name","value":"fork"}},{"kind":"Field","name":{"kind":"Name","value":"description"}},{"kind":"Field","name":{"kind":"Name","value":"leftOut"}},{"kind":"Field","name":{"kind":"Name","value":"gone"}},{"kind":"Field","name":{"kind":"Name","value":"primaryLanguage"}},{"kind":"Field","name":{"kind":"Name","value":"stars"}},{"kind":"Field","name":{"kind":"Name","value":"sizeKib"}},{"kind":"Field","name":{"kind":"Name","value":"lastCommitAt"}},{"kind":"Field","name":{"kind":"Name","value":"commitCount"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"resources"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ResourceFields"}}]}}]}}]} as unknown as DocumentNode<LeaveOutRepositoryPlainMutation, LeaveOutRepositoryPlainMutationVariables>;
export const RestoreRepositoryDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"RestoreRepository"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"restoreRepository"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ProjectFields"}},{"kind":"FragmentSpread","name":{"kind":"Name","value":"PreviewSizes"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ResourceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ProjectResource"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"foundAt"}},{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"evidence"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sign"}},{"kind":"Field","name":{"kind":"Name","value":"path"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ProjectFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Project"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"slug"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"subjectKey"}},{"kind":"Field","name":{"kind":"Name","value":"syncedAt"}},{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"fullName"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"defaultBranch"}},{"kind":"Field","name":{"kind":"Name","value":"private"}},{"kind":"Field","name":{"kind":"Name","value":"archived"}},{"kind":"Field","name":{"kind":"Name","value":"fork"}},{"kind":"Field","name":{"kind":"Name","value":"description"}},{"kind":"Field","name":{"kind":"Name","value":"leftOut"}},{"kind":"Field","name":{"kind":"Name","value":"gone"}},{"kind":"Field","name":{"kind":"Name","value":"primaryLanguage"}},{"kind":"Field","name":{"kind":"Name","value":"stars"}},{"kind":"Field","name":{"kind":"Name","value":"sizeKib"}},{"kind":"Field","name":{"kind":"Name","value":"lastCommitAt"}},{"kind":"Field","name":{"kind":"Name","value":"commitCount"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"resources"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ResourceFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"PreviewSizes"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Project"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"preview"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"mediaType"}},{"kind":"Field","name":{"kind":"Name","value":"byteSize"}}]}}]}}]}}]} as unknown as DocumentNode<RestoreRepositoryMutation, RestoreRepositoryMutationVariables>;
export const RestoreRepositoryPlainDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"RestoreRepositoryPlain"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"restoreRepository"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ProjectFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ResourceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ProjectResource"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"foundAt"}},{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"evidence"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sign"}},{"kind":"Field","name":{"kind":"Name","value":"path"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ProjectFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Project"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"slug"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"subjectKey"}},{"kind":"Field","name":{"kind":"Name","value":"syncedAt"}},{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"fullName"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"defaultBranch"}},{"kind":"Field","name":{"kind":"Name","value":"private"}},{"kind":"Field","name":{"kind":"Name","value":"archived"}},{"kind":"Field","name":{"kind":"Name","value":"fork"}},{"kind":"Field","name":{"kind":"Name","value":"description"}},{"kind":"Field","name":{"kind":"Name","value":"leftOut"}},{"kind":"Field","name":{"kind":"Name","value":"gone"}},{"kind":"Field","name":{"kind":"Name","value":"primaryLanguage"}},{"kind":"Field","name":{"kind":"Name","value":"stars"}},{"kind":"Field","name":{"kind":"Name","value":"sizeKib"}},{"kind":"Field","name":{"kind":"Name","value":"lastCommitAt"}},{"kind":"Field","name":{"kind":"Name","value":"commitCount"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"resources"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ResourceFields"}}]}}]}}]} as unknown as DocumentNode<RestoreRepositoryPlainMutation, RestoreRepositoryPlainMutationVariables>;
export const ConfirmProjectResourceDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ConfirmProjectResource"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"confirmProjectResource"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ResourceFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ResourceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ProjectResource"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"foundAt"}},{"kind":"Field","name":{"kind":"Name","value":"confirmedAt"}},{"kind":"Field","name":{"kind":"Name","value":"evidence"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sign"}},{"kind":"Field","name":{"kind":"Name","value":"path"}}]}}]}}]} as unknown as DocumentNode<ConfirmProjectResourceMutation, ConfirmProjectResourceMutationVariables>;
export const QueueProjectSourceBuildDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"QueueProjectSourceBuild"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"SourceBuildInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"queueSourceBuild"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"attempt"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}}]}}]}}]} as unknown as DocumentNode<QueueProjectSourceBuildMutation, QueueProjectSourceBuildMutationVariables>;
export const ProjectSourceBuildStatusDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ProjectSourceBuildStatus"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sourceBuild"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"attempt"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}}]}}]}}]} as unknown as DocumentNode<ProjectSourceBuildStatusQuery, ProjectSourceBuildStatusQueryVariables>;
export const ProjectBuildPlacementDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ProjectBuildPlacement"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"project"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"projectBuildPlacement"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"project"},"value":{"kind":"Variable","name":{"kind":"Name","value":"project"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pinned"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"target"}},{"kind":"Field","name":{"kind":"Name","value":"privateCheckout"}}]}},{"kind":"Field","name":{"kind":"Name","value":"candidates"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"target"}},{"kind":"Field","name":{"kind":"Name","value":"privateCheckout"}}]}}]}}]}}]} as unknown as DocumentNode<ProjectBuildPlacementQuery, ProjectBuildPlacementQueryVariables>;
export const SetProjectBuildPinDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SetProjectBuildPin"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"project"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"device"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setProjectBuildPin"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"project"},"value":{"kind":"Variable","name":{"kind":"Name","value":"project"}}},{"kind":"Argument","name":{"kind":"Name","value":"device"},"value":{"kind":"Variable","name":{"kind":"Name","value":"device"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pinned"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"target"}},{"kind":"Field","name":{"kind":"Name","value":"privateCheckout"}}]}},{"kind":"Field","name":{"kind":"Name","value":"candidates"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"target"}},{"kind":"Field","name":{"kind":"Name","value":"privateCheckout"}}]}}]}}]}}]} as unknown as DocumentNode<SetProjectBuildPinMutation, SetProjectBuildPinMutationVariables>;
export const QueueProjectDesktopBuildDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"QueueProjectDesktopBuild"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ProjectRecipeBuildInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"queueProjectBuild"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"attempt"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"placement"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"build"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"recipe"}},{"kind":"Field","name":{"kind":"Name","value":"commit"}},{"kind":"Field","name":{"kind":"Name","value":"target"}},{"kind":"Field","name":{"kind":"Name","value":"version"}}]}}]}}]}}]} as unknown as DocumentNode<QueueProjectDesktopBuildMutation, QueueProjectDesktopBuildMutationVariables>;
export const ProjectBuildListDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ProjectBuildList"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"project"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"first"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"jobs"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"projectId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"project"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"type"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"attempt"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"placement"}},{"kind":"Field","name":{"kind":"Name","value":"reason"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"build"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"recipe"}},{"kind":"Field","name":{"kind":"Name","value":"commit"}},{"kind":"Field","name":{"kind":"Name","value":"target"}},{"kind":"Field","name":{"kind":"Name","value":"version"}}]}}]}}]}}]}}]} as unknown as DocumentNode<ProjectBuildListQuery, ProjectBuildListQueryVariables>;
export const ProjectBuildLogDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ProjectBuildLog"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"job"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"job"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}},{"kind":"Field","name":{"kind":"Name","value":"log"}}]}}]}}]} as unknown as DocumentNode<ProjectBuildLogQuery, ProjectBuildLogQueryVariables>;
export const ForgeCodeDirectoryDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ForgeCodeDirectory"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"repository"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"ref"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"path"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"codeDirectory"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"repository"},"value":{"kind":"Variable","name":{"kind":"Name","value":"repository"}}},{"kind":"Argument","name":{"kind":"Name","value":"ref"},"value":{"kind":"Variable","name":{"kind":"Name","value":"ref"}}},{"kind":"Argument","name":{"kind":"Name","value":"path"},"value":{"kind":"Variable","name":{"kind":"Name","value":"path"}}},{"kind":"Argument","name":{"kind":"Name","value":"fresh"},"value":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"ref"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"entries"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"size"}}]}},{"kind":"Field","name":{"kind":"Name","value":"partial"}},{"kind":"Field","name":{"kind":"Name","value":"read"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ForgeReadFields"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgeReadFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ForgeRead"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"stale"}},{"kind":"Field","name":{"kind":"Name","value":"problem"}}]}}]} as unknown as DocumentNode<ForgeCodeDirectoryQuery, ForgeCodeDirectoryQueryVariables>;
export const ForgeCodeFileDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ForgeCodeFile"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"repository"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"ref"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"path"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"codeFile"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"repository"},"value":{"kind":"Variable","name":{"kind":"Name","value":"repository"}}},{"kind":"Argument","name":{"kind":"Name","value":"ref"},"value":{"kind":"Variable","name":{"kind":"Name","value":"ref"}}},{"kind":"Argument","name":{"kind":"Name","value":"path"},"value":{"kind":"Variable","name":{"kind":"Name","value":"path"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"size"}},{"kind":"Field","name":{"kind":"Name","value":"content"}},{"kind":"Field","name":{"kind":"Name","value":"text"}},{"kind":"Field","name":{"kind":"Name","value":"url"}}]}}]}}]} as unknown as DocumentNode<ForgeCodeFileQuery, ForgeCodeFileQueryVariables>;
export const ProjectAccessDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ProjectAccess"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"slug"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"project"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"slug"},"value":{"kind":"Variable","name":{"kind":"Name","value":"slug"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repositories"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"access"}}]}}]}}]}}]} as unknown as DocumentNode<ProjectAccessQuery, ProjectAccessQueryVariables>;
export const SharedProjectGroupsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"SharedProjectGroups"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"projectGroups"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"projectIds"}}]}}]}}]} as unknown as DocumentNode<SharedProjectGroupsQuery, SharedProjectGroupsQueryVariables>;
export const CreateSharedProjectGroupDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CreateSharedProjectGroup"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"name"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"projects"}},"type":{"kind":"NonNullType","type":{"kind":"ListType","type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"createProjectGroup"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"name"},"value":{"kind":"Variable","name":{"kind":"Name","value":"name"}}},{"kind":"Argument","name":{"kind":"Name","value":"projects"},"value":{"kind":"Variable","name":{"kind":"Name","value":"projects"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}}]}}]} as unknown as DocumentNode<CreateSharedProjectGroupMutation, CreateSharedProjectGroupMutationVariables>;
export const RenameSharedProjectGroupDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"RenameSharedProjectGroup"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"name"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"renameProjectGroup"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"name"},"value":{"kind":"Variable","name":{"kind":"Name","value":"name"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}}]}}]} as unknown as DocumentNode<RenameSharedProjectGroupMutation, RenameSharedProjectGroupMutationVariables>;
export const MoveSharedProjectsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"MoveSharedProjects"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"projects"}},"type":{"kind":"NonNullType","type":{"kind":"ListType","type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"group"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setProjectsGroup"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"projects"},"value":{"kind":"Variable","name":{"kind":"Name","value":"projects"}}},{"kind":"Argument","name":{"kind":"Name","value":"group"},"value":{"kind":"Variable","name":{"kind":"Name","value":"group"}}}]}]}}]} as unknown as DocumentNode<MoveSharedProjectsMutation, MoveSharedProjectsMutationVariables>;
export const DeleteSharedProjectGroupDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"DeleteSharedProjectGroup"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deleteProjectGroup"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}]}]}}]} as unknown as DocumentNode<DeleteSharedProjectGroupMutation, DeleteSharedProjectGroupMutationVariables>;
export const ImportDeviceProjectGroupDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ImportDeviceProjectGroup"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ProjectGroupImportInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"importProjectGroup"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}]}]}}]} as unknown as DocumentNode<ImportDeviceProjectGroupMutation, ImportDeviceProjectGroupMutationVariables>;
export const ForgeCommitsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ForgeCommits"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"repository"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"ref"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"commits"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"repository"},"value":{"kind":"Variable","name":{"kind":"Name","value":"repository"}}},{"kind":"Argument","name":{"kind":"Name","value":"ref"},"value":{"kind":"Variable","name":{"kind":"Name","value":"ref"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"30"}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}},{"kind":"Argument","name":{"kind":"Name","value":"fresh"},"value":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CommitFields"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ForgePageFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"read"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ForgeReadFields"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CommitChecksFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CommitChecks"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"passed"}},{"kind":"Field","name":{"kind":"Name","value":"failed"}},{"kind":"Field","name":{"kind":"Name","value":"pending"}},{"kind":"Field","name":{"kind":"Name","value":"failing"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CommitFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Commit"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sha"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"authorName"}},{"kind":"Field","name":{"kind":"Name","value":"authorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"committedAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"checks"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CommitChecksFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgePageFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"PageInfo"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgeReadFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ForgeRead"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"stale"}},{"kind":"Field","name":{"kind":"Name","value":"problem"}}]}}]} as unknown as DocumentNode<ForgeCommitsQuery, ForgeCommitsQueryVariables>;
export const ForgeBranchesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ForgeBranches"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"repository"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"branches"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"repository"},"value":{"kind":"Variable","name":{"kind":"Name","value":"repository"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"100"}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}},{"kind":"Argument","name":{"kind":"Name","value":"fresh"},"value":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"sha"}},{"kind":"Field","name":{"kind":"Name","value":"protected"}},{"kind":"Field","name":{"kind":"Name","value":"default"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ForgePageFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"read"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ForgeReadFields"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgePageFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"PageInfo"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgeReadFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ForgeRead"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"stale"}},{"kind":"Field","name":{"kind":"Name","value":"problem"}}]}}]} as unknown as DocumentNode<ForgeBranchesQuery, ForgeBranchesQueryVariables>;
export const ForgeReleasesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ForgeReleases"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"repository"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repositoryReleases"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"repository"},"value":{"kind":"Variable","name":{"kind":"Name","value":"repository"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"20"}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}},{"kind":"Argument","name":{"kind":"Name","value":"fresh"},"value":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"tag"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"draft"}},{"kind":"Field","name":{"kind":"Name","value":"prerelease"}},{"kind":"Field","name":{"kind":"Name","value":"publishedAt"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ForgePageFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"read"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ForgeReadFields"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgePageFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"PageInfo"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgeReadFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ForgeRead"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"stale"}},{"kind":"Field","name":{"kind":"Name","value":"problem"}}]}}]} as unknown as DocumentNode<ForgeReleasesQuery, ForgeReleasesQueryVariables>;
export const ForgePullRequestsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ForgePullRequests"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"repository"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"state"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"OpenOrClosed"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pullRequests"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"repository"},"value":{"kind":"Variable","name":{"kind":"Name","value":"repository"}}},{"kind":"Argument","name":{"kind":"Name","value":"state"},"value":{"kind":"Variable","name":{"kind":"Name","value":"state"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"20"}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}},{"kind":"Argument","name":{"kind":"Name","value":"fresh"},"value":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"PullRequestFields"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ForgePageFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"read"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ForgeReadFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"mergeMethods"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CommitChecksFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CommitChecks"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"passed"}},{"kind":"Field","name":{"kind":"Name","value":"failed"}},{"kind":"Field","name":{"kind":"Name","value":"pending"}},{"kind":"Field","name":{"kind":"Name","value":"failing"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"PullRequestFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"PullRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"number"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"draft"}},{"kind":"Field","name":{"kind":"Name","value":"authorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"headBranch"}},{"kind":"Field","name":{"kind":"Name","value":"headSha"}},{"kind":"Field","name":{"kind":"Name","value":"baseBranch"}},{"kind":"Field","name":{"kind":"Name","value":"fromFork"}},{"kind":"Field","name":{"kind":"Name","value":"headRepository"}},{"kind":"Field","name":{"kind":"Name","value":"labels"}},{"kind":"Field","name":{"kind":"Name","value":"updatedAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"mergeability"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"canMerge"}}]}},{"kind":"Field","name":{"kind":"Name","value":"checks"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CommitChecksFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgePageFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"PageInfo"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgeReadFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ForgeRead"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"stale"}},{"kind":"Field","name":{"kind":"Name","value":"problem"}}]}}]} as unknown as DocumentNode<ForgePullRequestsQuery, ForgePullRequestsQueryVariables>;
export const ForgeIssuesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ForgeIssues"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"repository"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"state"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"OpenOrClosed"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"issues"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"repository"},"value":{"kind":"Variable","name":{"kind":"Name","value":"repository"}}},{"kind":"Argument","name":{"kind":"Name","value":"state"},"value":{"kind":"Variable","name":{"kind":"Name","value":"state"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"30"}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}},{"kind":"Argument","name":{"kind":"Name","value":"fresh"},"value":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"IssueFields"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ForgePageFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"read"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ForgeReadFields"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"IssueFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Issue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"number"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"open"}},{"kind":"Field","name":{"kind":"Name","value":"closeReason"}},{"kind":"Field","name":{"kind":"Name","value":"authorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"labels"}},{"kind":"Field","name":{"kind":"Name","value":"assignees"}},{"kind":"Field","name":{"kind":"Name","value":"comments"}},{"kind":"Field","name":{"kind":"Name","value":"updatedAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"body"}},{"kind":"Field","name":{"kind":"Name","value":"bodyCut"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgePageFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"PageInfo"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgeReadFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ForgeRead"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"stale"}},{"kind":"Field","name":{"kind":"Name","value":"problem"}}]}}]} as unknown as DocumentNode<ForgeIssuesQuery, ForgeIssuesQueryVariables>;
export const ForgeIssueCommentsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ForgeIssueComments"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"repository"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"number"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"issueComments"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"repository"},"value":{"kind":"Variable","name":{"kind":"Name","value":"repository"}}},{"kind":"Argument","name":{"kind":"Name","value":"number"},"value":{"kind":"Variable","name":{"kind":"Name","value":"number"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"30"}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}},{"kind":"Argument","name":{"kind":"Name","value":"fresh"},"value":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"IssueCommentFields"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ForgePageFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"read"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ForgeReadFields"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"IssueCommentFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"IssueComment"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"authorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"body"}},{"kind":"Field","name":{"kind":"Name","value":"bodyCut"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgePageFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"PageInfo"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgeReadFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ForgeRead"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"stale"}},{"kind":"Field","name":{"kind":"Name","value":"problem"}}]}}]} as unknown as DocumentNode<ForgeIssueCommentsQuery, ForgeIssueCommentsQueryVariables>;
export const ForgeWorkflowsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ForgeWorkflows"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"repository"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"workflows"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"repository"},"value":{"kind":"Variable","name":{"kind":"Name","value":"repository"}}},{"kind":"Argument","name":{"kind":"Name","value":"fresh"},"value":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"active"}}]}}]}}]} as unknown as DocumentNode<ForgeWorkflowsQuery, ForgeWorkflowsQueryVariables>;
export const ForgeWorkflowRunsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"ForgeWorkflowRuns"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"repository"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"workflowRuns"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"repository"},"value":{"kind":"Variable","name":{"kind":"Name","value":"repository"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"20"}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}},{"kind":"Argument","name":{"kind":"Name","value":"fresh"},"value":{"kind":"Variable","name":{"kind":"Name","value":"fresh"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"WorkflowRunFields"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ForgePageFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"read"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"ForgeReadFields"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WorkflowRunFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WorkflowRun"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"runNumber"}},{"kind":"Field","name":{"kind":"Name","value":"event"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"conclusion"}},{"kind":"Field","name":{"kind":"Name","value":"branch"}},{"kind":"Field","name":{"kind":"Name","value":"headSha"}},{"kind":"Field","name":{"kind":"Name","value":"commitTitle"}},{"kind":"Field","name":{"kind":"Name","value":"actorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"fromFork"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"rerunnable"}},{"kind":"Field","name":{"kind":"Name","value":"failedJobsRerunnable"}},{"kind":"Field","name":{"kind":"Name","value":"cancellable"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgePageFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"PageInfo"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"ForgeReadFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"ForgeRead"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"at"}},{"kind":"Field","name":{"kind":"Name","value":"stale"}},{"kind":"Field","name":{"kind":"Name","value":"problem"}}]}}]} as unknown as DocumentNode<ForgeWorkflowRunsQuery, ForgeWorkflowRunsQueryVariables>;
export const ForgeCreateIssueDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ForgeCreateIssue"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"NewIssueInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"createIssue"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"IssueFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"IssueFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Issue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"number"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"open"}},{"kind":"Field","name":{"kind":"Name","value":"closeReason"}},{"kind":"Field","name":{"kind":"Name","value":"authorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"labels"}},{"kind":"Field","name":{"kind":"Name","value":"assignees"}},{"kind":"Field","name":{"kind":"Name","value":"comments"}},{"kind":"Field","name":{"kind":"Name","value":"updatedAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"body"}},{"kind":"Field","name":{"kind":"Name","value":"bodyCut"}}]}}]} as unknown as DocumentNode<ForgeCreateIssueMutation, ForgeCreateIssueMutationVariables>;
export const ForgeAddIssueCommentDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ForgeAddIssueComment"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"repository"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"number"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"body"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"addIssueComment"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"repository"},"value":{"kind":"Variable","name":{"kind":"Name","value":"repository"}}},{"kind":"Argument","name":{"kind":"Name","value":"number"},"value":{"kind":"Variable","name":{"kind":"Name","value":"number"}}},{"kind":"Argument","name":{"kind":"Name","value":"body"},"value":{"kind":"Variable","name":{"kind":"Name","value":"body"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"IssueCommentFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"IssueCommentFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"IssueComment"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"authorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"body"}},{"kind":"Field","name":{"kind":"Name","value":"bodyCut"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}}]}}]} as unknown as DocumentNode<ForgeAddIssueCommentMutation, ForgeAddIssueCommentMutationVariables>;
export const ForgeSetIssueOpenDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ForgeSetIssueOpen"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"repository"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"number"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"open"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"reason"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"IssueCloseReason"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setIssueOpen"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"repository"},"value":{"kind":"Variable","name":{"kind":"Name","value":"repository"}}},{"kind":"Argument","name":{"kind":"Name","value":"number"},"value":{"kind":"Variable","name":{"kind":"Name","value":"number"}}},{"kind":"Argument","name":{"kind":"Name","value":"open"},"value":{"kind":"Variable","name":{"kind":"Name","value":"open"}}},{"kind":"Argument","name":{"kind":"Name","value":"reason"},"value":{"kind":"Variable","name":{"kind":"Name","value":"reason"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"IssueFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"IssueFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"Issue"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"number"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"open"}},{"kind":"Field","name":{"kind":"Name","value":"closeReason"}},{"kind":"Field","name":{"kind":"Name","value":"authorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"labels"}},{"kind":"Field","name":{"kind":"Name","value":"assignees"}},{"kind":"Field","name":{"kind":"Name","value":"comments"}},{"kind":"Field","name":{"kind":"Name","value":"updatedAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"body"}},{"kind":"Field","name":{"kind":"Name","value":"bodyCut"}}]}}]} as unknown as DocumentNode<ForgeSetIssueOpenMutation, ForgeSetIssueOpenMutationVariables>;
export const ForgeMergePullRequestDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ForgeMergePullRequest"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"MergePullRequestInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"mergePullRequest"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"PullRequestFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"CommitChecksFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"CommitChecks"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"passed"}},{"kind":"Field","name":{"kind":"Name","value":"failed"}},{"kind":"Field","name":{"kind":"Name","value":"pending"}},{"kind":"Field","name":{"kind":"Name","value":"failing"}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"PullRequestFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"PullRequest"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"number"}},{"kind":"Field","name":{"kind":"Name","value":"title"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"draft"}},{"kind":"Field","name":{"kind":"Name","value":"authorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"headBranch"}},{"kind":"Field","name":{"kind":"Name","value":"headSha"}},{"kind":"Field","name":{"kind":"Name","value":"baseBranch"}},{"kind":"Field","name":{"kind":"Name","value":"fromFork"}},{"kind":"Field","name":{"kind":"Name","value":"headRepository"}},{"kind":"Field","name":{"kind":"Name","value":"labels"}},{"kind":"Field","name":{"kind":"Name","value":"updatedAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"mergeability"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"canMerge"}}]}},{"kind":"Field","name":{"kind":"Name","value":"checks"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"CommitChecksFields"}}]}}]}}]} as unknown as DocumentNode<ForgeMergePullRequestMutation, ForgeMergePullRequestMutationVariables>;
export const ForgeMergePullRequestsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ForgeMergePullRequests"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"pullRequests"}},"type":{"kind":"NonNullType","type":{"kind":"ListType","type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"PullRequestTargetInput"}}}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"method"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"MergeMethod"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"mergePullRequests"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"pullRequests"},"value":{"kind":"Variable","name":{"kind":"Name","value":"pullRequests"}}},{"kind":"Argument","name":{"kind":"Name","value":"method"},"value":{"kind":"Variable","name":{"kind":"Name","value":"method"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"number"}},{"kind":"Field","name":{"kind":"Name","value":"outcome"}},{"kind":"Field","name":{"kind":"Name","value":"message"}}]}}]}}]} as unknown as DocumentNode<ForgeMergePullRequestsMutation, ForgeMergePullRequestsMutationVariables>;
export const ForgeRerunWorkflowRunDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ForgeRerunWorkflowRun"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"repository"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"runId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"expectedHeadSha"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"rerunWorkflowRun"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"repository"},"value":{"kind":"Variable","name":{"kind":"Name","value":"repository"}}},{"kind":"Argument","name":{"kind":"Name","value":"runId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"runId"}}},{"kind":"Argument","name":{"kind":"Name","value":"expectedHeadSha"},"value":{"kind":"Variable","name":{"kind":"Name","value":"expectedHeadSha"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"WorkflowRunFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WorkflowRunFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WorkflowRun"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"runNumber"}},{"kind":"Field","name":{"kind":"Name","value":"event"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"conclusion"}},{"kind":"Field","name":{"kind":"Name","value":"branch"}},{"kind":"Field","name":{"kind":"Name","value":"headSha"}},{"kind":"Field","name":{"kind":"Name","value":"commitTitle"}},{"kind":"Field","name":{"kind":"Name","value":"actorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"fromFork"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"rerunnable"}},{"kind":"Field","name":{"kind":"Name","value":"failedJobsRerunnable"}},{"kind":"Field","name":{"kind":"Name","value":"cancellable"}}]}}]} as unknown as DocumentNode<ForgeRerunWorkflowRunMutation, ForgeRerunWorkflowRunMutationVariables>;
export const ForgeRerunFailedWorkflowJobsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ForgeRerunFailedWorkflowJobs"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"repository"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"runId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"expectedHeadSha"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"rerunFailedWorkflowJobs"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"repository"},"value":{"kind":"Variable","name":{"kind":"Name","value":"repository"}}},{"kind":"Argument","name":{"kind":"Name","value":"runId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"runId"}}},{"kind":"Argument","name":{"kind":"Name","value":"expectedHeadSha"},"value":{"kind":"Variable","name":{"kind":"Name","value":"expectedHeadSha"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"WorkflowRunFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WorkflowRunFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WorkflowRun"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"runNumber"}},{"kind":"Field","name":{"kind":"Name","value":"event"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"conclusion"}},{"kind":"Field","name":{"kind":"Name","value":"branch"}},{"kind":"Field","name":{"kind":"Name","value":"headSha"}},{"kind":"Field","name":{"kind":"Name","value":"commitTitle"}},{"kind":"Field","name":{"kind":"Name","value":"actorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"fromFork"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"rerunnable"}},{"kind":"Field","name":{"kind":"Name","value":"failedJobsRerunnable"}},{"kind":"Field","name":{"kind":"Name","value":"cancellable"}}]}}]} as unknown as DocumentNode<ForgeRerunFailedWorkflowJobsMutation, ForgeRerunFailedWorkflowJobsMutationVariables>;
export const ForgeCancelWorkflowRunDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ForgeCancelWorkflowRun"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"repository"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"runId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"expectedHeadSha"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"cancelWorkflowRun"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"repository"},"value":{"kind":"Variable","name":{"kind":"Name","value":"repository"}}},{"kind":"Argument","name":{"kind":"Name","value":"runId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"runId"}}},{"kind":"Argument","name":{"kind":"Name","value":"expectedHeadSha"},"value":{"kind":"Variable","name":{"kind":"Name","value":"expectedHeadSha"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"WorkflowRunFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WorkflowRunFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WorkflowRun"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"runNumber"}},{"kind":"Field","name":{"kind":"Name","value":"event"}},{"kind":"Field","name":{"kind":"Name","value":"status"}},{"kind":"Field","name":{"kind":"Name","value":"conclusion"}},{"kind":"Field","name":{"kind":"Name","value":"branch"}},{"kind":"Field","name":{"kind":"Name","value":"headSha"}},{"kind":"Field","name":{"kind":"Name","value":"commitTitle"}},{"kind":"Field","name":{"kind":"Name","value":"actorLogin"}},{"kind":"Field","name":{"kind":"Name","value":"fromFork"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"rerunnable"}},{"kind":"Field","name":{"kind":"Name","value":"failedJobsRerunnable"}},{"kind":"Field","name":{"kind":"Name","value":"cancellable"}}]}}]} as unknown as DocumentNode<ForgeCancelWorkflowRunMutation, ForgeCancelWorkflowRunMutationVariables>;
export const ForgeDispatchWorkflowDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ForgeDispatchWorkflow"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"DispatchWorkflowInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"dispatchWorkflow"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"workflowId"}},{"kind":"Field","name":{"kind":"Name","value":"branch"}},{"kind":"Field","name":{"kind":"Name","value":"acceptedAt"}}]}}]}}]} as unknown as DocumentNode<ForgeDispatchWorkflowMutation, ForgeDispatchWorkflowMutationVariables>;
export const RetentionDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Retention"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"retention"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"subject"}},{"kind":"Field","name":{"kind":"Name","value":"days"}},{"kind":"Field","name":{"kind":"Name","value":"minDays"}},{"kind":"Field","name":{"kind":"Name","value":"maxDays"}},{"kind":"Field","name":{"kind":"Name","value":"defaultDays"}}]}}]}}]} as unknown as DocumentNode<RetentionQuery, RetentionQueryVariables>;
export const SetRetentionDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SetRetention"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"subject"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"RetentionSubject"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"days"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setRetention"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"subject"},"value":{"kind":"Variable","name":{"kind":"Name","value":"subject"}}},{"kind":"Argument","name":{"kind":"Name","value":"days"},"value":{"kind":"Variable","name":{"kind":"Name","value":"days"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"subject"}},{"kind":"Field","name":{"kind":"Name","value":"days"}},{"kind":"Field","name":{"kind":"Name","value":"minDays"}},{"kind":"Field","name":{"kind":"Name","value":"maxDays"}},{"kind":"Field","name":{"kind":"Name","value":"defaultDays"}}]}}]}}]} as unknown as DocumentNode<SetRetentionMutation, SetRetentionMutationVariables>;
export const StartSessionDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"StartSession"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"StartSessionInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"startSession"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sessionId"}},{"kind":"Field","name":{"kind":"Name","value":"token"}},{"kind":"Field","name":{"kind":"Name","value":"tunnelPath"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"wakeSent"}}]}}]}}]} as unknown as DocumentNode<StartSessionMutation, StartSessionMutationVariables>;
export const EndSessionDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"EndSession"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"endSession"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"startedAt"}},{"kind":"Field","name":{"kind":"Name","value":"endedAt"}},{"kind":"Field","name":{"kind":"Name","value":"endReason"}}]}}]}}]} as unknown as DocumentNode<EndSessionMutation, EndSessionMutationVariables>;
export const TestConnectionDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"TestConnection"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ConnectionTestInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"testConnection"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"reachable"}},{"kind":"Field","name":{"kind":"Name","value":"authenticated"}},{"kind":"Field","name":{"kind":"Name","value":"hostKey"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"algorithm"}},{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"hostKeyChanged"}},{"kind":"Field","name":{"kind":"Name","value":"message"}}]}}]}}]} as unknown as DocumentNode<TestConnectionMutation, TestConnectionMutationVariables>;
export const AcceptHostKeyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"AcceptHostKey"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"fingerprintSha256"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"acceptHostKey"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"fingerprintSha256"},"value":{"kind":"Variable","name":{"kind":"Name","value":"fingerprintSha256"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"algorithm"}},{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}}]}}]} as unknown as DocumentNode<AcceptHostKeyMutation, AcceptHostKeyMutationVariables>;
export const TestRemoteConnectionDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"TestRemoteConnection"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ConnectionTestInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"testConnection"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"reachable"}},{"kind":"Field","name":{"kind":"Name","value":"authenticated"}},{"kind":"Field","name":{"kind":"Name","value":"hostKey"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"algorithm"}},{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"hostKeyChanged"}},{"kind":"Field","name":{"kind":"Name","value":"message"}},{"kind":"Field","name":{"kind":"Name","value":"serverCertificate"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"subject"}},{"kind":"Field","name":{"kind":"Name","value":"notAfter"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}},{"kind":"Field","name":{"kind":"Name","value":"certificateChanged"}},{"kind":"Field","name":{"kind":"Name","value":"certificateMatched"}}]}}]}}]} as unknown as DocumentNode<TestRemoteConnectionMutation, TestRemoteConnectionMutationVariables>;
export const AcceptServerCertificateDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"AcceptServerCertificate"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"fingerprintSha256"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"acceptServerCertificate"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"fingerprintSha256"},"value":{"kind":"Variable","name":{"kind":"Name","value":"fingerprintSha256"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"subject"}},{"kind":"Field","name":{"kind":"Name","value":"notAfter"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}}]}}]} as unknown as DocumentNode<AcceptServerCertificateMutation, AcceptServerCertificateMutationVariables>;
export const AcceptVncServerCertificateDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"AcceptVncServerCertificate"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"fingerprintSha256"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"acceptVncServerCertificate"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"fingerprintSha256"},"value":{"kind":"Variable","name":{"kind":"Name","value":"fingerprintSha256"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"fingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"subject"}},{"kind":"Field","name":{"kind":"Name","value":"notAfter"}},{"kind":"Field","name":{"kind":"Name","value":"firstSeenAt"}}]}}]}}]} as unknown as DocumentNode<AcceptVncServerCertificateMutation, AcceptVncServerCertificateMutationVariables>;
export const DeviceTransferDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"DeviceTransfer"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"device"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"transfer"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"copy"}},{"kind":"Field","name":{"kind":"Name","value":"paste"}}]}}]}}]}}]} as unknown as DocumentNode<DeviceTransferQuery, DeviceTransferQueryVariables>;
export const SetRdpCredentialDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SetRdpCredential"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"credential"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"PasswordCredentialInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setRdpCredential"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"credential"},"value":{"kind":"Variable","name":{"kind":"Name","value":"credential"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}}]}}]}}]} as unknown as DocumentNode<SetRdpCredentialMutation, SetRdpCredentialMutationVariables>;
export const SetVncCredentialDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SetVncCredential"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"credential"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"PasswordCredentialInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setVncCredential"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"credential"},"value":{"kind":"Variable","name":{"kind":"Name","value":"credential"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"credentialStored"}}]}}]}}]} as unknown as DocumentNode<SetVncCredentialMutation, SetVncCredentialMutationVariables>;
export const DeviceSessionsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"DeviceSessions"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"first"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"after"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sessions"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}},{"kind":"Argument","name":{"kind":"Name","value":"after"},"value":{"kind":"Variable","name":{"kind":"Name","value":"after"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"pageInfo"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"hasNextPage"}},{"kind":"Field","name":{"kind":"Name","value":"endCursor"}}]}},{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"operatorName"}},{"kind":"Field","name":{"kind":"Name","value":"startedAt"}},{"kind":"Field","name":{"kind":"Name","value":"endedAt"}},{"kind":"Field","name":{"kind":"Name","value":"endReason"}}]}}]}}]}}]}}]} as unknown as DocumentNode<DeviceSessionsQuery, DeviceSessionsQueryVariables>;
export const OpenFilesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"OpenFiles"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"sessionId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"openFiles"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"sessionId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"sessionId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sessionId"}},{"kind":"Field","name":{"kind":"Name","value":"token"}},{"kind":"Field","name":{"kind":"Name","value":"tunnelPath"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}}]}}]}}]} as unknown as DocumentNode<OpenFilesMutation, OpenFilesMutationVariables>;
export const LiveSessionsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"LiveSessions"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"first"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sessions"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"live"},"value":{"kind":"BooleanValue","value":true}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"edges"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"node"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"operatorName"}},{"kind":"Field","name":{"kind":"Name","value":"startedAt"}},{"kind":"Field","name":{"kind":"Name","value":"clientAddr"}}]}}]}}]}}]}}]} as unknown as DocumentNode<LiveSessionsQuery, LiveSessionsQueryVariables>;
export const LiveSessionChangedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"subscription","name":{"kind":"Name","value":"LiveSessionChanged"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sessionChanged"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"session"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"deviceName"}},{"kind":"Field","name":{"kind":"Name","value":"protocol"}},{"kind":"Field","name":{"kind":"Name","value":"operatorName"}},{"kind":"Field","name":{"kind":"Name","value":"startedAt"}},{"kind":"Field","name":{"kind":"Name","value":"clientAddr"}},{"kind":"Field","name":{"kind":"Name","value":"endedAt"}},{"kind":"Field","name":{"kind":"Name","value":"endReason"}}]}}]}}]}}]} as unknown as DocumentNode<LiveSessionChangedSubscription, LiveSessionChangedSubscriptionVariables>;
export const WakeDeviceDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"WakeDevice"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"wakeDevice"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sentAt"}},{"kind":"Field","name":{"kind":"Name","value":"relayName"}}]}}]}}]} as unknown as DocumentNode<WakeDeviceMutation, WakeDeviceMutationVariables>;
export const SourcesDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Sources"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sources"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"key"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"accounts"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"sourceKey"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"instanceKey"}},{"kind":"Field","name":{"kind":"Name","value":"health"}},{"kind":"Field","name":{"kind":"Name","value":"pausedBy"}},{"kind":"Field","name":{"kind":"Name","value":"lastSyncAt"}},{"kind":"Field","name":{"kind":"Name","value":"lastError"}},{"kind":"Field","name":{"kind":"Name","value":"syncing"}},{"kind":"Field","name":{"kind":"Name","value":"runs"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"20"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"trigger"}},{"kind":"Field","name":{"kind":"Name","value":"startedAt"}},{"kind":"Field","name":{"kind":"Name","value":"endedAt"}},{"kind":"Field","name":{"kind":"Name","value":"outcome"}},{"kind":"Field","name":{"kind":"Name","value":"inserted"}},{"kind":"Field","name":{"kind":"Name","value":"changed"}},{"kind":"Field","name":{"kind":"Name","value":"unchanged"}},{"kind":"Field","name":{"kind":"Name","value":"removed"}},{"kind":"Field","name":{"kind":"Name","value":"error"}}]}}]}}]}}]}}]} as unknown as DocumentNode<SourcesQuery, SourcesQueryVariables>;
export const ConnectGithubAppDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ConnectGithubApp"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"GithubAppInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"connectGithubApp"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"sourceKey"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"instanceKey"}},{"kind":"Field","name":{"kind":"Name","value":"health"}},{"kind":"Field","name":{"kind":"Name","value":"pausedBy"}},{"kind":"Field","name":{"kind":"Name","value":"lastSyncAt"}},{"kind":"Field","name":{"kind":"Name","value":"lastError"}},{"kind":"Field","name":{"kind":"Name","value":"syncing"}},{"kind":"Field","name":{"kind":"Name","value":"runs"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"20"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"trigger"}},{"kind":"Field","name":{"kind":"Name","value":"startedAt"}},{"kind":"Field","name":{"kind":"Name","value":"endedAt"}},{"kind":"Field","name":{"kind":"Name","value":"outcome"}},{"kind":"Field","name":{"kind":"Name","value":"inserted"}},{"kind":"Field","name":{"kind":"Name","value":"changed"}},{"kind":"Field","name":{"kind":"Name","value":"unchanged"}},{"kind":"Field","name":{"kind":"Name","value":"removed"}},{"kind":"Field","name":{"kind":"Name","value":"error"}}]}}]}}]}}]} as unknown as DocumentNode<ConnectGithubAppMutation, ConnectGithubAppMutationVariables>;
export const SyncSourceAccountDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SyncSourceAccount"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"syncSourceAccount"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"sourceKey"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"instanceKey"}},{"kind":"Field","name":{"kind":"Name","value":"health"}},{"kind":"Field","name":{"kind":"Name","value":"pausedBy"}},{"kind":"Field","name":{"kind":"Name","value":"lastSyncAt"}},{"kind":"Field","name":{"kind":"Name","value":"lastError"}},{"kind":"Field","name":{"kind":"Name","value":"syncing"}},{"kind":"Field","name":{"kind":"Name","value":"runs"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"20"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"trigger"}},{"kind":"Field","name":{"kind":"Name","value":"startedAt"}},{"kind":"Field","name":{"kind":"Name","value":"endedAt"}},{"kind":"Field","name":{"kind":"Name","value":"outcome"}},{"kind":"Field","name":{"kind":"Name","value":"inserted"}},{"kind":"Field","name":{"kind":"Name","value":"changed"}},{"kind":"Field","name":{"kind":"Name","value":"unchanged"}},{"kind":"Field","name":{"kind":"Name","value":"removed"}},{"kind":"Field","name":{"kind":"Name","value":"error"}}]}}]}}]}}]} as unknown as DocumentNode<SyncSourceAccountMutation, SyncSourceAccountMutationVariables>;
export const SetSourceAccountPausedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"SetSourceAccountPaused"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"paused"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"setSourceAccountPaused"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"paused"},"value":{"kind":"Variable","name":{"kind":"Name","value":"paused"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"sourceKey"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"instanceKey"}},{"kind":"Field","name":{"kind":"Name","value":"health"}},{"kind":"Field","name":{"kind":"Name","value":"pausedBy"}},{"kind":"Field","name":{"kind":"Name","value":"lastSyncAt"}},{"kind":"Field","name":{"kind":"Name","value":"lastError"}},{"kind":"Field","name":{"kind":"Name","value":"syncing"}},{"kind":"Field","name":{"kind":"Name","value":"runs"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"20"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"trigger"}},{"kind":"Field","name":{"kind":"Name","value":"startedAt"}},{"kind":"Field","name":{"kind":"Name","value":"endedAt"}},{"kind":"Field","name":{"kind":"Name","value":"outcome"}},{"kind":"Field","name":{"kind":"Name","value":"inserted"}},{"kind":"Field","name":{"kind":"Name","value":"changed"}},{"kind":"Field","name":{"kind":"Name","value":"unchanged"}},{"kind":"Field","name":{"kind":"Name","value":"removed"}},{"kind":"Field","name":{"kind":"Name","value":"error"}}]}}]}}]}}]} as unknown as DocumentNode<SetSourceAccountPausedMutation, SetSourceAccountPausedMutationVariables>;
export const RemoveSourceAccountDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"RemoveSourceAccount"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deleteRecords"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Boolean"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"removeSourceAccount"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"deleteRecords"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deleteRecords"}}}]}]}}]} as unknown as DocumentNode<RemoveSourceAccountMutation, RemoveSourceAccountMutationVariables>;
export const SourceAccountChangedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"subscription","name":{"kind":"Name","value":"SourceAccountChanged"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sourceAccountChanged"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"sourceKey"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"instanceKey"}},{"kind":"Field","name":{"kind":"Name","value":"health"}},{"kind":"Field","name":{"kind":"Name","value":"pausedBy"}},{"kind":"Field","name":{"kind":"Name","value":"lastSyncAt"}},{"kind":"Field","name":{"kind":"Name","value":"lastError"}},{"kind":"Field","name":{"kind":"Name","value":"syncing"}},{"kind":"Field","name":{"kind":"Name","value":"runs"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"IntValue","value":"20"}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"trigger"}},{"kind":"Field","name":{"kind":"Name","value":"startedAt"}},{"kind":"Field","name":{"kind":"Name","value":"endedAt"}},{"kind":"Field","name":{"kind":"Name","value":"outcome"}},{"kind":"Field","name":{"kind":"Name","value":"inserted"}},{"kind":"Field","name":{"kind":"Name","value":"changed"}},{"kind":"Field","name":{"kind":"Name","value":"unchanged"}},{"kind":"Field","name":{"kind":"Name","value":"removed"}},{"kind":"Field","name":{"kind":"Name","value":"error"}}]}}]}}]}}]} as unknown as DocumentNode<SourceAccountChangedSubscription, SourceAccountChangedSubscriptionVariables>;
export const GithubBrowserFlowDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"GithubBrowserFlow"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"sources"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"key"}},{"kind":"Field","name":{"kind":"Name","value":"connectPageUrl"}}]}}]}}]} as unknown as DocumentNode<GithubBrowserFlowQuery, GithubBrowserFlowQueryVariables>;
export const GithubConnectDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"GithubConnect"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"githubConnect"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"phase"}},{"kind":"Field","name":{"kind":"Name","value":"startedBy"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"pageUrl"}},{"kind":"Field","name":{"kind":"Name","value":"appSlug"}},{"kind":"Field","name":{"kind":"Name","value":"ownerLogin"}},{"kind":"Field","name":{"kind":"Name","value":"installUrl"}},{"kind":"Field","name":{"kind":"Name","value":"appSettingsUrl"}},{"kind":"Field","name":{"kind":"Name","value":"failure"}},{"kind":"Field","name":{"kind":"Name","value":"message"}},{"kind":"Field","name":{"kind":"Name","value":"account"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"health"}},{"kind":"Field","name":{"kind":"Name","value":"pausedBy"}}]}}]}}]}}]} as unknown as DocumentNode<GithubConnectQuery, GithubConnectQueryVariables>;
export const StartGithubConnectDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"StartGithubConnect"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"StartGithubConnectInput"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"startGithubConnect"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"phase"}},{"kind":"Field","name":{"kind":"Name","value":"startedBy"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"pageUrl"}},{"kind":"Field","name":{"kind":"Name","value":"appSlug"}},{"kind":"Field","name":{"kind":"Name","value":"ownerLogin"}},{"kind":"Field","name":{"kind":"Name","value":"installUrl"}},{"kind":"Field","name":{"kind":"Name","value":"appSettingsUrl"}},{"kind":"Field","name":{"kind":"Name","value":"failure"}},{"kind":"Field","name":{"kind":"Name","value":"message"}},{"kind":"Field","name":{"kind":"Name","value":"account"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"health"}},{"kind":"Field","name":{"kind":"Name","value":"pausedBy"}}]}}]}}]}}]} as unknown as DocumentNode<StartGithubConnectMutation, StartGithubConnectMutationVariables>;
export const OpenGithubConnectDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"OpenGithubConnect"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"openGithubConnect"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"url"}}]}}]}}]} as unknown as DocumentNode<OpenGithubConnectMutation, OpenGithubConnectMutationVariables>;
export const CancelGithubConnectDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CancelGithubConnect"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"cancelGithubConnect"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"phase"}},{"kind":"Field","name":{"kind":"Name","value":"startedBy"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"pageUrl"}},{"kind":"Field","name":{"kind":"Name","value":"appSlug"}},{"kind":"Field","name":{"kind":"Name","value":"ownerLogin"}},{"kind":"Field","name":{"kind":"Name","value":"installUrl"}},{"kind":"Field","name":{"kind":"Name","value":"appSettingsUrl"}},{"kind":"Field","name":{"kind":"Name","value":"failure"}},{"kind":"Field","name":{"kind":"Name","value":"message"}},{"kind":"Field","name":{"kind":"Name","value":"account"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"health"}},{"kind":"Field","name":{"kind":"Name","value":"pausedBy"}}]}}]}}]}}]} as unknown as DocumentNode<CancelGithubConnectMutation, CancelGithubConnectMutationVariables>;
export const GithubConnectChangedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"subscription","name":{"kind":"Name","value":"GithubConnectChanged"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"githubConnectChanged"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"phase"}},{"kind":"Field","name":{"kind":"Name","value":"startedBy"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"pageUrl"}},{"kind":"Field","name":{"kind":"Name","value":"appSlug"}},{"kind":"Field","name":{"kind":"Name","value":"ownerLogin"}},{"kind":"Field","name":{"kind":"Name","value":"installUrl"}},{"kind":"Field","name":{"kind":"Name","value":"appSettingsUrl"}},{"kind":"Field","name":{"kind":"Name","value":"failure"}},{"kind":"Field","name":{"kind":"Name","value":"message"}},{"kind":"Field","name":{"kind":"Name","value":"account"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"health"}},{"kind":"Field","name":{"kind":"Name","value":"pausedBy"}}]}}]}}]}}]} as unknown as DocumentNode<GithubConnectChangedSubscription, GithubConnectChangedSubscriptionVariables>;
export const VpnDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"Vpn"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"vpn"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"VpnPictureFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"VpnNodeFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"VpnNode"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"role"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}},{"kind":"Field","name":{"kind":"Name","value":"routes"}},{"kind":"Field","name":{"kind":"Name","value":"waitingRoutes"}},{"kind":"Field","name":{"kind":"Name","value":"online"}},{"kind":"Field","name":{"kind":"Name","value":"lastSeen"}},{"kind":"Field","name":{"kind":"Name","value":"keyExpiry"}},{"kind":"Field","name":{"kind":"Name","value":"keyState"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"relayRegion"}},{"kind":"Field","name":{"kind":"Name","value":"inAnima"}},{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"VpnPictureFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"VpnPicture"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"readAt"}},{"kind":"Field","name":{"kind":"Name","value":"fresh"}},{"kind":"Field","name":{"kind":"Name","value":"hub"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"VpnNodeFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"sites"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"site"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"subnet"}}]}},{"kind":"Field","name":{"kind":"Name","value":"router"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"VpnNodeFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"relayRegion"}},{"kind":"Field","name":{"kind":"Name","value":"hasPingCheck"}},{"kind":"Field","name":{"kind":"Name","value":"waitingRouter"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"VpnNodeFields"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"VpnNodeFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"broker"}}]}}]} as unknown as DocumentNode<VpnQuery, VpnQueryVariables>;
export const VpnLoginServerDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"VpnLoginServer"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"vpnLoginServer"}}]}}]} as unknown as DocumentNode<VpnLoginServerQuery, VpnLoginServerQueryVariables>;
export const VpnChangedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"subscription","name":{"kind":"Name","value":"VpnChanged"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"vpnChanged"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"VpnPictureFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"VpnNodeFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"VpnNode"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"os"}},{"kind":"Field","name":{"kind":"Name","value":"role"}},{"kind":"Field","name":{"kind":"Name","value":"tags"}},{"kind":"Field","name":{"kind":"Name","value":"routes"}},{"kind":"Field","name":{"kind":"Name","value":"waitingRoutes"}},{"kind":"Field","name":{"kind":"Name","value":"online"}},{"kind":"Field","name":{"kind":"Name","value":"lastSeen"}},{"kind":"Field","name":{"kind":"Name","value":"keyExpiry"}},{"kind":"Field","name":{"kind":"Name","value":"keyState"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"relayRegion"}},{"kind":"Field","name":{"kind":"Name","value":"inAnima"}},{"kind":"Field","name":{"kind":"Name","value":"device"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"VpnPictureFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"VpnPicture"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"readAt"}},{"kind":"Field","name":{"kind":"Name","value":"fresh"}},{"kind":"Field","name":{"kind":"Name","value":"hub"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"VpnNodeFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"sites"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"site"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"subnet"}}]}},{"kind":"Field","name":{"kind":"Name","value":"router"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"VpnNodeFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"path"}},{"kind":"Field","name":{"kind":"Name","value":"relayRegion"}},{"kind":"Field","name":{"kind":"Name","value":"hasPingCheck"}},{"kind":"Field","name":{"kind":"Name","value":"waitingRouter"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"VpnNodeFields"}}]}}]}},{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"VpnNodeFields"}}]}},{"kind":"Field","name":{"kind":"Name","value":"broker"}}]}}]} as unknown as DocumentNode<VpnChangedSubscription, VpnChangedSubscriptionVariables>;
export const CreateVpnInviteDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CreateVpnInvite"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"createVpnInvite"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"key"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"steps"}}]}}]}}]} as unknown as DocumentNode<CreateVpnInviteMutation, CreateVpnInviteMutationVariables>;
export const CreateRouterKeyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CreateRouterKey"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"siteId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"createRouterKey"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"siteId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"siteId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"key"}},{"kind":"Field","name":{"kind":"Name","value":"expiresAt"}},{"kind":"Field","name":{"kind":"Name","value":"steps"}}]}}]}}]} as unknown as DocumentNode<CreateRouterKeyMutation, CreateRouterKeyMutationVariables>;
export const RegisterVpnNodeDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"RegisterVpnNode"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"authId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"registerVpnNode"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"authId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"authId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"keyExpiry"}}]}}]}}]} as unknown as DocumentNode<RegisterVpnNodeMutation, RegisterVpnNodeMutationVariables>;
export const RenewVpnKeyDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"RenewVpnKey"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"name"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"renewVpnKey"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"name"},"value":{"kind":"Variable","name":{"kind":"Name","value":"name"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}},{"kind":"Field","name":{"kind":"Name","value":"address"}},{"kind":"Field","name":{"kind":"Name","value":"keyExpiry"}}]}}]}}]} as unknown as DocumentNode<RenewVpnKeyMutation, RenewVpnKeyMutationVariables>;
export const ApproveSiteRouteDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ApproveSiteRoute"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"siteId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"approveSiteRoute"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"siteId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"siteId"}}}]}]}}]} as unknown as DocumentNode<ApproveSiteRouteMutation, ApproveSiteRouteMutationVariables>;
export const CreateWebInterfaceDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"CreateWebInterface"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"WebInterfaceInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"createWebInterface"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"deviceId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"deviceId"}}},{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"WebInterfaceFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WebInterfaceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebInterface"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"openIn"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedFingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedAt"}}]}}]} as unknown as DocumentNode<CreateWebInterfaceMutation, CreateWebInterfaceMutationVariables>;
export const UpdateWebInterfaceDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"UpdateWebInterface"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"input"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"WebInterfaceInput"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"updateWebInterface"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"input"},"value":{"kind":"Variable","name":{"kind":"Name","value":"input"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"WebInterfaceFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WebInterfaceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebInterface"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"openIn"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedFingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedAt"}}]}}]} as unknown as DocumentNode<UpdateWebInterfaceMutation, UpdateWebInterfaceMutationVariables>;
export const DeleteWebInterfaceDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"DeleteWebInterface"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"deleteWebInterface"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}}]}]}}]} as unknown as DocumentNode<DeleteWebInterfaceMutation, DeleteWebInterfaceMutationVariables>;
export const AcceptWebInterfaceSuggestionDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"AcceptWebInterfaceSuggestion"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"checkId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"acceptWebInterfaceSuggestion"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"checkId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"checkId"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"WebInterfaceFields"}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"WebInterfaceFields"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WebInterface"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"label"}},{"kind":"Field","name":{"kind":"Name","value":"url"}},{"kind":"Field","name":{"kind":"Name","value":"openIn"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedFingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedAt"}}]}}]} as unknown as DocumentNode<AcceptWebInterfaceSuggestionMutation, AcceptWebInterfaceSuggestionMutationVariables>;
export const DismissWebInterfaceSuggestionDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"DismissWebInterfaceSuggestion"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"checkId"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"dismissWebInterfaceSuggestion"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"checkId"},"value":{"kind":"Variable","name":{"kind":"Name","value":"checkId"}}}]}]}}]} as unknown as DocumentNode<DismissWebInterfaceSuggestionMutation, DismissWebInterfaceSuggestionMutationVariables>;
export const AcceptWebCertificateDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"AcceptWebCertificate"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"id"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"ID"}}}},{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"fingerprintSha256"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"acceptWebCertificate"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"id"},"value":{"kind":"Variable","name":{"kind":"Name","value":"id"}}},{"kind":"Argument","name":{"kind":"Name","value":"fingerprintSha256"},"value":{"kind":"Variable","name":{"kind":"Name","value":"fingerprintSha256"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedFingerprintSha256"}},{"kind":"Field","name":{"kind":"Name","value":"pinnedAt"}}]}}]}}]} as unknown as DocumentNode<AcceptWebCertificateMutation, AcceptWebCertificateMutationVariables>;
export const RunningWorkDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"RunningWork"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"first"}},"type":{"kind":"NamedType","name":{"kind":"Name","value":"Int"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","alias":{"kind":"Name","value":"queued"},"name":{"kind":"Name","value":"jobs"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"state"},"value":{"kind":"EnumValue","value":"QUEUED"}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"RunningJob"}}]}}]}},{"kind":"Field","alias":{"kind":"Name","value":"claimed"},"name":{"kind":"Name","value":"jobs"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"state"},"value":{"kind":"EnumValue","value":"CLAIMED"}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"RunningJob"}}]}}]}},{"kind":"Field","alias":{"kind":"Name","value":"preparing"},"name":{"kind":"Name","value":"jobs"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"state"},"value":{"kind":"EnumValue","value":"PREPARING"}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"RunningJob"}}]}}]}},{"kind":"Field","alias":{"kind":"Name","value":"running"},"name":{"kind":"Name","value":"jobs"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"state"},"value":{"kind":"EnumValue","value":"RUNNING"}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"RunningJob"}}]}}]}},{"kind":"Field","alias":{"kind":"Name","value":"finishing"},"name":{"kind":"Name","value":"jobs"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"state"},"value":{"kind":"EnumValue","value":"FINISHING"}},{"kind":"Argument","name":{"kind":"Name","value":"first"},"value":{"kind":"Variable","name":{"kind":"Name","value":"first"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"nodes"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"FragmentSpread","name":{"kind":"Name","value":"RunningJob"}}]}}]}}]}},{"kind":"FragmentDefinition","name":{"kind":"Name","value":"RunningJob"},"typeCondition":{"kind":"NamedType","name":{"kind":"Name","value":"WorkJob"}},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"type"}},{"kind":"Field","name":{"kind":"Name","value":"kind"}},{"kind":"Field","name":{"kind":"Name","value":"projectId"}},{"kind":"Field","name":{"kind":"Name","value":"repository"}},{"kind":"Field","name":{"kind":"Name","value":"state"}},{"kind":"Field","name":{"kind":"Name","value":"deviceId"}},{"kind":"Field","name":{"kind":"Name","value":"createdAt"}},{"kind":"Field","name":{"kind":"Name","value":"claimedAt"}},{"kind":"Field","name":{"kind":"Name","value":"placement"}}]}}]} as unknown as DocumentNode<RunningWorkQuery, RunningWorkQueryVariables>;