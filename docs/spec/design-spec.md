---
kind: Specification
state: Approved
evidence: `AGENTS.md` names it the source of truth.
---

# Anima Design Specification

| Item | Value |
| --- | --- |
| Document | Anima design specification |
| Version | 0.2 |
| Date | 2026-11-28 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Status | The header of this document holds the state (PLN-020). History: For review. Version 0.2 (2026-11-28) adds items from the monitoring sweep of 2026-11-28 (vault note "Ideas from Monitoring"): CHK-015 to CHK-018, CHK-020 to CHK-024, MW-005, MET-033 to MET-044, DEV-029 to DEV-032, NOT-009 to NOT-020 and INT-005 to INT-007. None of them is approved; OD-28 to OD-42 of Section 11 hold the decisions. Version 0.2 (2026-11-28) also adds proposed requirements from the all-in-one sweep of 2026-11-28 (the note "Ideas from All-in-One" of the business vault; checked against `origin/dev` at `9491da4dd`): CLI-005, API-011, SEC-012, UI-033 to UI-035, DEV-033 to DEV-039, RA-051 to RA-055, WEB-012, CHK-025, CHK-026, NOT-021, MET-045 to MET-047, INT-008, INT-009, SET-007, and the open decisions OD-43 to OD-60. They are not approved. Each names its idea in that note. Version 0.2 (2026-11-28) also adds proposed requirements from the remote access sweep of 2026-11-28 (the note "Ideas from Remote Access" of the business vault; checked against `origin/dev` at `3ff9f95ba`): RA-060 to RA-087 (Section 6.3.6), INT-010, and the open decisions OD-69 to OD-82. They are not approved. Each names its idea in that note. Version 0.2 (2026-11-28) also adds the follow-ups of the all-in-one sweep (the vault note "Ideas from All-in-One"; checked against `plan/sweeps` at `fdd28337c`): NET-007 and the open decision OD-83, which are not approved, and notes on DEV-032 and NOT-009, which do not change them. On 2026-12-02 the operator decides OD-83 (R-NEW-mdnshub): NET-007 is approved as changed. On 2026-12-02 the operator decides OD-51 (R-NEW-sudopassword): RA-053 is approved as changed. On 2026-12-02 the operator decides OD-52 (R-NEW-autoreconnect): RA-054 is approved as changed, and RA-055 is not approved. On 2026-12-02 the operator decides OD-66 (R-NEW-troubleshooter): RA-056 to RA-059 are approved as changed. On 2026-12-02 the operator decides OD-69 (R-NEW-reconnectkeys): RA-060 and RA-061 are approved as changed. On 2026-12-02 the operator decides OD-73 (R-NEW-sessionmetrics): RA-067 to RA-069 are approved as changed. On 2026-12-02 the operator decides OD-74 (R-NEW-sessionview): RA-070, RA-071 and RA-073 are approved as changed, and RA-072 is not approved. On 2026-12-02 the operator decides OD-75 (R-NEW-ownclient): RA-074 is approved as changed. On 2026-12-02 the operator decides OD-76 (R-NEW-wakeandtests): RA-075 and RA-076 are approved as changed. On 2026-12-02 the operator decides OD-77 (R-NEW-sshcert): RA-077 is approved as changed. On 2026-12-02 the operator decides OD-78 (R-NEW-desktophold): RA-078 is not approved, and it is asked again with its text corrected. |

## 0. Writing rules for this document

This document uses Simplified Technical English (STE). Obey these rules when you change this document:

1. Write one instruction in one sentence.
2. Keep a procedural sentence to 20 words or fewer.
3. Keep a descriptive sentence to 25 words or fewer.
4. Use the active voice.
5. Use "must" for a requirement. Use "can" for a permitted action.
6. Use one term for one item. Use the terms in Section 2.
7. Keep a paragraph to 6 sentences or fewer.

Each requirement has an identifier, for example `DEV-001`. Do not change an identifier after you publish it.

## 1. Purpose and scope

### 1.1 Purpose

Anima is an application that manages the devices on a home network or a small private network. Anima has three primary functions:

- Remote access. The operator connects to a device with SSH or RDP.
- Monitoring. Anima checks the uptime of each device. Anima also records the resource usage of each device.
- Device management. Anima manages all of the operator's own compute resources from one place. A later version may also run virtual machines and containers (R-109).

### 1.2 Reference products

Anima uses the functions of these products as a reference:

| Product | Licence | Function that Anima uses as a reference |
| --- | --- | --- |
| Apache Guacamole (`guacamole-server`) | Apache 2.0 | Remote access with SSH, RDP and VNC through a gateway |
| Uptime Kuma | MIT | Uptime checks, status history and notifications |

Anima uses `guacd` from Guacamole as a separate process. Anima does not copy source code from Uptime Kuma.

### 1.3 Target platforms

| Platform | Package | Phase |
| --- | --- | --- |
| macOS | Tauri desktop application | 1 |
| Linux | Tauri desktop application | 1 |
| Windows 11 x86_64 | Native desktop, CLI, host services and local NSIS installer (WIN1, WIN2) | Local trial; acceptance Open |
| Web | Static web application that the hub serves | 3 |
| iOS | Tauri mobile application | 5 |
| Android | Tauri mobile application | 5 |

The desktop applications are the first priority. Do not start the web, iOS and Android work until Phase 2 is complete. [mobile-plan.md](../plans/mobile-plan.md) is the plan for iOS and Android (operator, 2026-11-16).

The macOS, Linux and Windows desktop packages also carry the command line (Section 6.10). Section 3.11 gives the installation rules. A public website gives the install links (Section 3.12).

### 1.4 Out of scope for this version

- Publishing a Windows release. The operator authorized the Windows release workflow and Authenticode implementation on 2026-11-20; setting cloud credentials or publishing still needs a release instruction. WIN1 and WIN2 authorize the native Windows client, persistent link and daemon, local hub, builder, CLI installation, MCP setup, supported stay-awake controls and Windows update packaging, without WSL (operator, 2026-11-20). Local implementation and acceptance belong to WIN2 in projects-and-builds-plan.md; this authorization does not publish a release.
- Multiple operators with different permissions.
- File transfer between the client and a device.
- Access from outside the private network. Each client must be on the same network as the hub and the devices (Section 4.1).
- A package manager channel for the desktop package, the daemon or the hub, for example Homebrew or apt (INS-008). The `anima` command line alone is not in this list: it has a Homebrew formula in a tap and a crates.io crate (INS-010 to INS-013, R-151).
- An MCP server that listens on the network. The MCP server uses standard input and standard output only (MCP-001).

## 2. Terms

| Term | Meaning |
| --- | --- |
| Operator | The person who uses Anima. |
| Device | A computer, server, virtual machine or network appliance that Anima manages. |
| Client | The Anima application that the operator uses: desktop, web or iOS. |
| Hub | The Anima server process. It runs all the time on the private network. |
| Gateway | The `guacd` process. It converts RDP and VNC into the Guacamole protocol. SSH does not use it: the hub runs SSH itself (R-062). |
| Session | One remote access connection from the client to a device. |
| Check | One test that finds if a device or a service is available. |
| Heartbeat | The result of one check at one time. |
| Metric | One measured value of resource usage, for example CPU usage. |
| Credential | A user name with a password, or a user name with an SSH private key. |
| Command line | The `anima` program. The operator and scripts use it in a terminal (Section 6.10). Its full-screen view, `anima tui`, is part of it. Neither is the client. |
| MCP server | The `anima mcp` command of the command line. It gives the hub functions to an AI agent as tools (Section 6.10). |
| AI agent | A program that an AI model controls, for example a coding agent. It is not `anima-daemon`, the metrics program of Section 6.6. |
| Actor kind | The type of actor that did a recorded action: User, Agent or Hub (LOG-012). Agent means an AI agent. |

## 3. System architecture

### 3.1 Overview

Anima has three components: the client, the hub and the gateway.

```text
+-------------------------+          +------------------------------------+
| Client                  |  HTTPS   | Hub (Docker host on the network)   |
| - Tauri desktop (macOS, |  + WSS   |                                    |
|   Linux)                +--------->+  anima-hub (Rust, axum)            |
| - Web (Phase 3)         |          |    | GraphQL API (async-graphql)   |
| - iOS (Phase 5)         |          |    | WebSocket tunnel              |
+-------------------------+          |    | Check scheduler               |
                                     |    | Metric collector              |
                                     |    | Logger                        |
                                     |    v                               |
                                     |  guacd (gateway, port 4822)        |
                                     |  PostgreSQL (port 5432)            |
                                     +----+--------------+----------------+
                                          | SSH / RDP    | ICMP, TCP, HTTP,
                                          v              v DNS, SSH, API
                                     +---------------------------+
                                     | Devices                   |
                                     +---------------------------+
```

The command line and the MCP server (Section 6.10) use the same GraphQL API as the client. They are not a fourth component: they add no route and no process to the hub.

### 3.2 Reasons for this architecture

1. Uptime monitoring must continue when the client is closed. Thus a process must run all the time. The hub is this process.
2. A web browser cannot open an SSH or RDP connection. Thus the web client needs a server between the browser and the device.
3. The gateway gives one remote access method to all clients. The desktop, web and iOS clients use the same display code (`guacamole-common-js`).
4. The gateway already supports SSH, RDP, VNC and Telnet. Anima does not write a new RDP implementation.

### 3.3 Client

| Item | Decision |
| --- | --- |
| Fonts and icons | IBM Plex Sans for interface text and IBM Plex Mono for machine text by default; OpenDyslexic Nerd Font as a Settings choice; Nerd Font icons. See Section 5.2. |
| Framework | Tauri 2 |
| Native layer | Rust |
| User interface | TypeScript in the Tauri web view. See Section 11 for the framework decision. |
| Remote display | `guacamole-common-js` |
| Secret storage | The operating system key store: macOS Keychain, Linux Secret Service, Windows Credential Manager |

- **CLI-001.** The client must use the same user interface code on all platforms.
- **CLI-002.** The client must keep the hub address in local settings. The web client has no hub address field. It talks only to the hub that served it. (D-5, R-081)
- **CLI-003.** The client must keep the hub access token in the operating system key store. The web client has no key store. It must keep a browser token in an `HttpOnly` cookie named `__Host-anima` (`Secure`, `SameSite=Strict`, `Path=/`). The token lives 7 days, with no refresh. The hub must accept the cookie only when `Origin` equals the public origin. (D-3, R-081)
- **CLI-004.** The client must not keep device credentials. The hub keeps device credentials.
- **CLI-005.** Proposed; not approved (OD-43). The web client must have a web application manifest: the name, the theme colour of the palette, a maskable icon of 192 px and of 512 px, and the display `standalone`. It must not have a service worker. The CSP of K7 (`contracts/conventions.md`, `default-src 'self'`) permits a manifest from the same origin. Source: tyxak/remotepower@f08333b `server/html/manifest.json:1-41` (MIT, copy; it uses `minimal-ui` and one icon for `any` and `maskable`, so change both); the display `standalone` from Runtipi (GPL-3.0, idea). All-in-one sweep, idea 10. Today `apps/client/src/app.html:7` has only an `apple-touch-icon`, and `apps/client/static` has no manifest.

Tray counts. CLI-006 and CLI-007 are proposed and not approved (OD-62). They are not built. CLI-008 is withdrawn before approval. Source: the agent multiplexer sweep of 2026-11-28 (the vault note Ideas from Agent Multiplexers, item 23).

- **CLI-006.** The menu bar or tray item of the desktop application (AWK-004) must show two counts of Code threads: the threads that need the person (the count of THR-057) and the threads in the state Working. On macOS, the counts are text beside the icon. On Linux and Windows, they are in the tooltip, or in the first line of the menu where the tray has no tooltip. With no such thread, the item shows no count. Proposed, not approved (OD-62).
- **CLI-007.** The same tooltip or first line must give, for each agent account, the limit window with the highest used share: the program, the share and the time of its reset (AIS-022). It must not show the email address of the account. Proposed, not approved (OD-62).
- **CLI-008.** Withdrawn before approval (2026-11-28): the count on the dock is slice C7 of [agent-threads.md](../proposals/agent-threads.md), with its settings in THR-061 and its rules in THR-215.

Evidence for CLI-006 and CLI-007. Today the tray item has the fixed tooltip "Anima.ing" and the stay-awake lines only (`apps/desktop/src-tauri/src/stay_awake/tray.rs:61-82`). The count of THR-057 shows only in the navigation (`apps/client/src/lib/nav/Nav.svelte:72`). The counts come from the thread states of [agent-threads.md](../proposals/agent-threads.md), and CLI-006 must use the same count as the count on the dock of slice C7, so the tray, the dock and the window cannot disagree. Sources, each MIT: Nimbalyst derives one count for each surface with a pure function (`packages/electron/src/main/tray/fleetSnapshot.ts@6410b0f`; a port); VibeTunnel puts the counts in the menu bar title (`mac/VibeTunnel/Presentation/Components/StatusBarIconController.swift@f78324f:26-40`; an idea). Paradev sets a dock and taskbar badge (`apps/desktop/src/main/lib/dock-icon.ts@3b7eb11:262-277`; MIT; an idea), which is evidence for slice C7, not for this section. A port keeps the notice of its source. Not verified: which Linux desktops show a tray tooltip with the Tauri version of the shell.

### 3.4 Hub

| Item | Decision |
| --- | --- |
| Language | Rust |
| Web framework | axum |
| API | GraphQL with `async-graphql`. See Section 3.7. |
| Database | PostgreSQL. See Section 3.6. |
| Package | Docker image. A Docker Compose file starts the hub, the gateway and the database together. |

- **HUB-001.** The hub must supply a GraphQL API for devices, checks, metrics, logs and settings.
- **HUB-002.** The hub must supply a WebSocket tunnel between the client and the gateway.
- **HUB-003.** The hub must run the checks on a schedule.
- **HUB-004.** The hub must collect the metrics on a schedule.
- **HUB-005.** The hub must keep heartbeats and metrics for the periods in DB-009. A later setting can change these periods.

### 3.5 Gateway

- **GW-001.** The gateway must use the official `guacamole/guacd` Docker image as its base. The Anima image adds only fonts (RA-011; since R-062 SSH no longer needs the terminal font in the gateway).
- **GW-002.** Only the hub must connect to the gateway. Do not publish port 4822 outside the Docker network.
- **GW-003.** The gateway has no authentication. A process that can connect to port 4822 can open a connection to any host. Thus GW-002 is a security requirement.
- **GW-004.** If the gateway runs on a different host in a later version, the hub must connect to it with TLS.

The gateway does only the protocol work: RDP and VNC connections (SSH goes through the hub's terminal tunnel, R-062), the display and file streams. The Guacamole Java web application does all other work. Anima does not use the Java web application. Thus the hub must do this work:

- **GW-010. Handshake.** The hub must send `select`, read `args` and agree the protocol version. Then the hub must send `size`, `audio`, `video`, `image`, `timezone` and `name`. The hub must send `connect` last, with a value for each argument. Then the hub must read `ready`.
- **GW-011. Tunnel.** The hub must relay the WebSocket subprotocol `guacamole` to the gateway. The hub must answer the internal tunnel instructions and `ping`. The hub must close the tunnel when it gets an instruction that is not valid.
- **GW-012. Parameters.** The hub must make all connection arguments from the database and the credential store. The client can set only these values: screen size, DPI, time zone and terminal colour scheme.
- **GW-013. Forbidden client values.** The client must not set `hostname`, `port`, credentials, `recording-path`, `drive-path`, `sftp-root-directory`, `typescript-path` or `wol-*` values.
- **GW-014. Session control.** The hub must keep the gateway connection ID of each live session. The client must not see this ID.
- **GW-015. Credential prompt.** If the gateway asks for a missing credential with `required`, the client must ask the operator (RDP and VNC; SSH has no prompt for a missing credential since R-062, K4 Section 8.2). The hub must not keep this value unless the operator selects "Save".

### 3.6 Database

Anima uses PostgreSQL. For this version, the database runs on the same host as the hub, in the same Docker Compose file. A later version can move the database to a different host.

| Item | Decision |
| --- | --- |
| Version | PostgreSQL 17 or later |
| Rust access | `sqlx` with compile-time checked queries |
| Schema changes | `sqlx` migrations in the hub repository. A one-shot `migrate` step applies them as the owner role before the hub starts. The hub serves as a runtime role that owns nothing (LOG-006). |
| Data volume | A named Docker volume |

- **DB-001.** Only the hub must connect to the database. Do not publish port 5432 outside the Docker network.
- **DB-002.** The hub must read the database password from a Docker secret or from an environment file. Do not write the password in the Compose file.
- **DB-003.** The hub must use a database role that has access to the Anima database only.
- **DB-004.** The heartbeat, metric and log tables must use time partitions with one partition for each day.
- **DB-005.** The hub must delete old partitions when they are older than the retention period. Do not use row-by-row deletion for this.
- **DB-006.** The hub must make a database connection pool at start. The hub must stop with a clear error if the database is not available after 60 seconds.
- **DB-007.** The Docker Compose file must include a backup procedure that uses `pg_dump`.
- **DB-008.** The hub must keep aggregate tables for heartbeats and metrics: one row for each minute, each hour and each day. The hub must update them when it writes raw data.
- **DB-009.** The hub must keep raw heartbeats and metrics for 30 days. Keep minute aggregates for 7 days, hour aggregates for 90 days and day aggregates for 2 years.
- **DB-010.** Each schema migration must be safe to run on a large database. A long data change must run in parts and must continue after an interruption.
- **DB-011.** The schema must define each default value, for example the number of retries. Do not keep defaults only in the code.

### 3.7 API

The hub supplies one GraphQL API at the path `/graphql`.

| Operation type | Use |
| --- | --- |
| Query | Read devices, checks, heartbeats, metrics, sessions, logs and settings. |
| Mutation | Add, change and delete items. Start a session. Pause a check. |
| Subscription | Send live changes to the client: device status, new heartbeats, new metrics, new log entries. |

- **API-001.** The hub must write the API in Rust with `async-graphql` on axum.
- **API-002.** Subscriptions must use the `graphql-transport-ws` protocol over WebSocket.
- **API-003.** Every operation must require a valid access token, except `login` and `signInBrowser`. A document that has no access token is permitted only when it is exactly one `login` or one `signInBrowser`. (D-4, R-081, R-111)
- **API-004.** The hub must set a maximum query depth of 10 and a maximum query complexity. The hub must refuse a query that is more than these limits.
- **API-005.** The hub must use a data loader for related items, so that one query does not cause many database queries.
- **API-006.** Lists must use cursor pagination.
- **API-007.** The hub must disable schema introspection and the GraphQL playground in production builds.
- **API-008.** The hub must write the schema to a file (`schema.graphql`) at build time. The client must generate its TypeScript types from this file.
- **API-009.** The remote access stream must not use GraphQL. The hub must send it through the separate WebSocket tunnel (HUB-002). A GraphQL mutation gives the client a single-use token for the tunnel.
- **API-010.** A GraphQL error must not show internal details, for example SQL text or file paths, to the client.
- **API-011.** Proposed; not approved (OD-43). A gate must compare `contracts/schema.graphql` with the schema at the tag of each release of the desktop and phone applications that the operator lists as supported. It must fail on a change that breaks such an application: a removed field or argument, a changed type, a new required argument. Source: the idea of the client contract of Umbrel, getumbrel/umbrel@1cd9cd6 `packages/umbreld/source/modules/server/trpc/client-contract.ts:7-40` (PolyForm Noncommercial: idea only); a diff of the GraphQL schema is the cheaper first step. All-in-one sweep, idea 37. Today `crates/hub/tests/it/contract.rs` tests the hub against `schema.graphql`, and the codegen of the client has `--check`; nothing compares with a released application. ROL-037 of [daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md) has the same rule for the daemon.

### 3.8 Logs

Anima keeps three types of log.

| Log type | Content | Location | Retention |
| --- | --- | --- | --- |
| Process log | Technical events of the hub process: start, stop, errors, warnings, slow queries, scheduler events | Standard output in JSON format. Docker collects it. | Docker log rotation: 10 files of 10 MB |
| Event log | Events that the operator must see: device status changes, check failures, session start and end, errors | PostgreSQL table `event_log` | 90 days |
| Audit log | Each change to the hub: login, logout, add, change and delete of items, power actions. Each entry records who did it: the operator, an AI agent or the hub itself (Section 3.8.1) | PostgreSQL table `audit_log` | 1 year |

- **LOG-001.** The hub must use the Rust `tracing` crate for all process log entries.
- **LOG-002.** Each process log entry must have a time, a level, a module name and a message. Each entry must also have a request ID when it is part of a request.
- **LOG-003.** The operator must be able to set the process log level with the environment variable `ANIMA_LOG`. The default level is `info`.
- **LOG-004.** Each event log entry and each audit log entry must have a time, a severity, a source and a message. It must also have the related device, if there is one.
- **LOG-005.** The audit log must record who did the action, what changed, the time and the client IP address.
- **LOG-006.** The hub must not change or delete an audit log entry before the end of the retention period.
- **LOG-007.** No log must contain a password, a private key, an access token or the content of a session.
- **LOG-008.** The desktop client must write its own process log to the operating system log folder. The operator must be able to open this folder from the Settings page.
- **LOG-009.** The client must show the event log in a Logs panel on the Devices page. It must also show it in the Logs tab of the device detail view. The operator must be able to filter it by time, severity, device and source.
- **LOG-010.** The client must receive new event log entries through a GraphQL subscription.
- **LOG-011.** The Logs panel must follow new entries while the operator is at the end of the list. When the operator scrolls away from the end, new entries must not move the list. A "N new" button then shows the count and goes to the end. A Live and Paused switch stops and starts the follow. The `/` key moves the focus to the search field, except in a text field or a session tab. (R-115)

#### 3.8.1 Actor kinds

The operator's rule (operator, 2026-11-13): "We can clasify agent (meaning AI agent did the work, Hub meaning code did the work and User meaning human did the work".

| Actor kind | Meaning | Examples |
| --- | --- | --- |
| User | A person did the action. | The operator in the client. The operator at a terminal with the command line. A script that the operator runs. |
| Agent | An AI agent did the action. | A coding agent through the MCP server. A program that uses an API key made for an agent. |
| Hub | The code of Anima did the action. No person and no AI agent asked for it. | The check scheduler. A retention run. A policy. |

Before LOG-012 the hub stored only the operator name and the client IP address for each audit log entry. It could not tell an AI agent from the operator, or an API key from a login token. The requirements LOG-012 to LOG-020 change that. They are built in the hub, the command line and the MCP server (operator, 2026-11-13). The audit list of the client (LOG-020, first item) is not built.

- **LOG-012.** Each audit log entry must have an actor kind. The actor kind must be exactly one of User, Agent or Hub. (operator, 2026-11-13)
- **LOG-013.** Each event log entry must have an actor kind. An entry that a request caused takes the actor kind of that request. All other entries are Hub.
- **LOG-014.** The hub must decide the actor kind with these rules, in this order:
  1. Hub, when no request caused the action.
  2. Agent, when the request has the agent declaration (LOG-016) or uses an API key made for an agent (LOG-015).
  3. User, for each other request.
- **LOG-015.** Each API key must have the attribute "made for", with the value `USER` or `AGENT`. `USER` is for a script that the operator runs. `AGENT` is for an AI agent. The operator must set the attribute when the operator makes the key. The attribute must not change after that. A key made before this requirement is `USER`.
- **LOG-016.** The agent declaration is the header `Anima-Actor: agent` on `POST /graphql`. For a subscription, it is the field `"actor": "agent"` in the `connection_init` payload. The MCP server must send the declaration with each request. `agent` is the only value. The hub must ignore each other value.
- **LOG-017.** A request must not be able to lower its actor kind. No header, field or argument can make a request User or Hub. The hub must record Agent when the key is an agent key or the declaration is present, also when only one of the two applies.
- **LOG-018.** Each audit log entry that a request caused must also record the token kind: login token, browser token or API key. For an API key, the entry must record the name of the key. The entry must never contain the token or a part of it (LOG-007). A Hub entry has no token kind and no key name.
- **LOG-019.** A request with a builder token (BLD-022) or a daemon token (MET-013) comes from a program of Anima. The hub must record an event log entry from such a request as Hub.
- **LOG-020.** The actor kind must show as a word in each of these places, never as a colour only (UI-003):
  - the audit list of the client, with a filter by actor kind (not built: the client has no audit list yet);
  - `anima audit list`, as a column, with the filter `--actor user|agent|hub`;
  - the MCP tool `anima_audit_list`, as a field of each entry.

  An entry that was written before LOG-012 has no actor kind. Each place must show "Not recorded" for it. The hub must not add an actor kind to an old entry (LOG-006). The client has no audit list today; build order follows CMD-030.

Reason for the direction of trust: a wrong "User" hides the work of an AI agent, and a wrong "Agent" hides nothing. Thus a program can only raise its actor kind to Agent. The hub controls the API key attribute, so the key is the strong signal. The declaration is a second signal for a program that holds the operator's login token.

A Hub entry keeps the operator who started the thing that the hub acted on, if there is one. For example, when the hub ends a session at a timeout or at shutdown, the entry names the operator who started the session, with the kind Hub. If there is no such operator, the entry names the operator "Anima" with the nil operator ID (OD-15). The hub refuses an unknown header value without an error, so the value cannot be used to probe the hub. The declaration only raises the actor kind, so the hub accepts it from each client; the browser cannot send it, because CORS does not allow the header.

Limits (accepted risks, operator, 2026-11-13):

- The program makes the declaration. A program that runs with the operator's login token and sends no declaration is recorded as User. The reliable method to mark the work of an AI agent is an API key made for an agent.
- Each API key that was made before LOG-015 is `USER`. Thus an AI agent that uses an old key is recorded as User. This continues until the operator makes a new key for the agent, made for `AGENT`, and revokes the old key.
- A database trigger refuses each change of `made_for`. The trigger does not stop the hub's own database role: that role can delete a key row and insert it again with another value. Thus the trigger is defence in depth only. The hub code is the control.
- The hub refuses a request from outside the permitted networks before it knows who sent the request. It records this refusal as a Hub event, although an outside request caused it.

These requirements change the frozen contracts K1, K2 and K7 (CON-001). The operator decided the change on 2026-11-13 (Section 11, OD-15); each addition in the contracts is marked "(operator, 2026-11-13, LOG-012 to LOG-020; ruling number to be assigned)". The build also changed K3 (`contracts/hub-domains.md`: `Operator.actor`, `NewEvent.actor`, the `Actor` type) and the K6 fixture keys (`madeFor`). The review fixes changed K3 again: `wake` takes the actor kind of the caller, and `wakeDevice` audits a failed wake too (operator, 2026-11-13; ruling number to be assigned). The table lists the additions:

| Contract | File | Addition |
| --- | --- | --- |
| K1 | `contracts/schema.graphql` | `enum ActorKind { USER AGENT HUB }` |
| K1 | `contracts/schema.graphql` | `enum TokenKind { LOGIN BROWSER API_KEY }` |
| K1 | `contracts/schema.graphql` | `enum MadeFor { USER AGENT }` |
| K1 | `contracts/schema.graphql` | `AuditEntry.actorKind: ActorKind` (null for an entry written before LOG-012) |
| K1 | `contracts/schema.graphql` | `AuditEntry.tokenKind: TokenKind` and `AuditEntry.apiKeyName: String` (null for Hub and for an old entry) |
| K1 | `contracts/schema.graphql` | `Query.audit` gets the argument `actorKind: ActorKind` |
| K1 | `contracts/schema.graphql` | `Event.actorKind: ActorKind` (null for an entry written before LOG-013) |
| K1 | `contracts/schema.graphql` | `ApiKeyInput.madeFor: MadeFor!` (required) and `ApiKey.madeFor: MadeFor!` |
| K2 | `contracts/database.md` | `events.audit_log` gets `actor_kind`, `token_kind` and `api_key_name`, each `text null` with a check on its values |
| K2 | `contracts/database.md` | `events.event_log` gets `actor_kind text null`; `access.api_tokens` gets `made_for text null`, required for kind `api_key` |
| K7 | `contracts/conventions.md` | "Authentication transport": the header `Anima-Actor: agent` and the `connection_init` field `"actor": "agent"` |
| K7 | `contracts/conventions.md` | "Logging": the standard field `actor_kind` |

`AuditEntry.operatorName` is required in K1. The ruling must also decide its value for a Hub entry.

#### 3.8.2 Hash chain of the audit log

State: approved (operator, 2026-11-17, R-138). The operator said on 2026-11-17: "Lets build out the Tamper-evident audit log". Only phase L0 of [GH-2](../work-items/device-manager/GH-2.md) is in scope (OD-W9).

Purpose: a change to an old audit log entry, or the removal of an entry, shows. The chain does not stop a change. It does not protect against a person who can write to the database and writes a new chain (see "Limits" below).

- **LOG-021.** Each audit log entry must have one link in the hash chain. A link has a sequence number, the hash of the link before it, and its own hash. Sequence numbers start at 1 and have no gap. The hub must write the entry and its link in the same transaction.
- **LOG-022.** The hash of a link is SHA-256 of the UTF-8 bytes of one JSON object in the canonical form of RFC 8785 (JCS). The object has these 14 members, each always present:

  | Member | Value |
  | --- | --- |
  | `seq` | The sequence number, a JSON number |
  | `previous` | The hash of the link before, 64 lower-case hexadecimal characters |
  | `id` | The entry ID, a UUID in lower case with hyphens |
  | `at` | The time of the entry in UTC, `YYYY-MM-DDTHH:MM:SS.ffffffZ` (6 digits) |
  | `operatorId` | A UUID in lower case with hyphens |
  | `operatorName`, `action`, `targetType`, `targetId` | The stored text |
  | `clientAddr` | The address only: IPv4 in dotted decimal, IPv6 in the form of RFC 5952 |
  | `change` | The stored JSON value, after the redaction (LOG-007) |
  | `actorKind`, `tokenKind` | The stored text (`user`, `agent`, `hub`; `login`, `browser`, `api_key`), or `null` |
  | `apiKeyName` | The stored text, or `null` |

  The hub must compute the hash from the values that the database stored (the values that the insert returns), not from the values that it sent.
- **LOG-023.** The link with sequence number 1 is the first link. Its previous hash is 64 zeros.
- **LOG-024.** Before the hub reads the newest link, it must take one lock for the chain: a PostgreSQL transaction advisory lock with a fixed key. The lock stays until the end of the transaction. Thus two writes at the same time make one chain. The sequence number is the primary key of the links, so a write that does not take the lock fails and writes nothing.
- **LOG-025.** The links are in the table `events.audit_chain`. The table has no partitions. The hub role can only read and insert links (R-016). A link holds only the sequence number, the entry ID and time, and two hashes. It holds no value of the entry (LOG-007). Thus a link stays when the retention drops its entry (one year, LOG-006), and the chain stays whole from link 1.
- **LOG-026.** The migration adds the table and changes no entry (LOG-006). When the chain is empty, the hub must link each entry that exists, in the order of time and then ID, before it writes an audit entry: at start, before it serves a request or starts a task, and in each `anima-hub operator` command that writes to the audit log. After that, the hub must not link an entry that it did not write.
- **LOG-027.** The check of the chain reads each link in the order of the sequence number, and each entry. It must report the first fault that it finds, with the sequence number, the entry ID and the time. The faults are:
  - Changed: the hash of the entry and the link do not agree. This shows a changed field, and two entries that changed places.
  - Missing: a link has no entry, and the UTC day of the entry is in the retention period.
  - Broken: a sequence number is missing, or the previous hash of a link is not the hash of the link before it.
  - Not linked: an entry has no link. This shows an entry that the hub did not write.

  The check must also report the number of links, the number of entries that the retention dropped, and the hash and sequence number of the newest link (the head). The check changes nothing.
- **LOG-028.** The check runs when the operator asks for it (the API, `anima audit verify`, the MCP tool `anima_audit_verify`) and once each day in the hub. When the daily check finds a fault, the hub must write an event log entry with the severity Error, the source Hub and the actor kind Hub. The client shows this event in the Logs panel (LOG-009); it has no other place for the check. The hub must continue to work and to write entries. It must not repair the chain.

Limits (what L0 does not protect against):

- A person who can write to the database can change entries and then write new links from that point to the end. The check then passes. This person can be the owner role, a superuser, root on the host, the customer in the container of a hosted hub (root there), or a person who edits a backup. The only defence is a copy of the head that is kept outside the hub: when the head later does not agree with the copy, the chain was written again. L0 keeps no such copy (the anchor is deferred, [deferred.md](../deferred.md)). The operator can write down the head that `anima audit verify` shows.
- The removal of the newest entries together with their links shows only against such a copy.
- A restore of a backup (FND-006) gives a chain that passes. It has no entry that was written after the backup.
- The chain shows a change. It does not show who made the change, and it does not get the old value back.

### 3.9 Desktop releases and updates

The desktop app updates itself, as Sparkle does on macOS. The hub queues each release and builder computers build and publish it (Section 3.10). The app downloads a new version in the background and asks the operator to restart.

```text
"Release <version>" ─► hub queues one job for each target ─► builder builds, signs, uploads ─► hub verifies, writes <target>/latest.json
                                                                                     │
desktop app ── at start and every 4 hours ── GET latest.json ── version differs? ── download, verify signature, install
                                                                                     │
                                                                  banner "Restart to update" ─► relaunch
```

| Item | Value |
| --- | --- |
| Host | Cloudflare R2 bucket `anima-releases` at `https://releases.anima.ing` (public, so the app needs no credential) (R-107) |
| Feed URL | `https://releases.anima.ing/{{target}}-{{arch}}/latest.json`, one feed for each target (BLD-067) |
| Version | Chosen by the operator in the release form (BLD-001, BLD-002). Do not commit version changes. |
| Platforms | macOS universal (`.app.tar.gz` for the updater, `Anima.dmg` for people), Linux x86_64 (`.AppImage`) |
| Updater signature | Tauri updater key pair. The public key is in `tauri.conf.json`. The private key is a secret file of the hub, which signs each release (BLD-045, R-117). For a release that a workflow builds, the job signs with a copy of the key that is a secret of GitHub (R-173; not built). |
| macOS signature | Developer ID Application certificate of team `7GDLG48PV6`, named in `bundle.macOS.signingIdentity` of `tauri.conf.json`, and notarization with the `notarytool` keychain profile `anima-notary` (BLD-083 to BLD-085, R-116). |
| Rollback | `allowDowngrades: true`. To roll back, the operator writes an older `latest.json` to the target by hand (BLD-069). |

- **UPD-001.** The desktop app must check the feed at start and then every 4 hours. Development builds, the web client and the iOS client must not check and must not load the updater plugin. A trial bundle that a person builds on a computer (`trial-bundle.sh`) is a development build in this rule: the published version can be lower than its own, and it must keep its version. Its Settings row says that it is a local build that does not update itself (defect DEF-001 of the work items, 2026-11-18).
- **UPD-002.** The app must verify the signature of each update with the public key in the app before it installs the update. If the signature is not correct, the app must not install the update. It must record the failure and continue.
- **UPD-003.** The app must download an update without a prompt. It must install the update only when the operator selects "Restart to update" or quits the app, so that the files of the running app do not change under it. The app must not restart until the operator selects "Restart to update", because a restart can stop live sessions. The desktop shell does the install at the quit, because the window that holds the download is gone then. A quit that the operating system forces can lose the download; a later check gets it again (changed by R-NEW-updateatrestart; the first form: "The app must download and install an update without a prompt."). Not built: the app still installs at once (`apps/client/src/lib/desktop/updater.ts:67-77`).
- **UPD-004.** When an update is downloaded and verified, the client must show a banner with the text "Anima <version> is ready" and a "Restart to update" button (changed by R-NEW-updateatrestart; the first form: "When an update is installed", "Anima <version> is installed"). The banner must have `role="status"`.
- **UPD-005.** After one update is downloaded, the app must stop checking until it restarts (changed by R-NEW-updateatrestart; the first form: "After one update is installed").
- **UPD-006.** The Settings page must show an "Updates" row with the current version, the update state and a "Check for updates" button. A failed check must not show an error dialog; the next check runs at the usual time.
- **UPD-007.** A release must start only from the Builds view (BLD-001). R-107 moved the release off GitHub Actions, and R-114 removed `release.yml`. A workflow of GitHub Actions on a runner of the operator can build a release (R-171), and its job signs the updater file with the updater key, which is a secret of GitHub (R-173, which amends R-117 and R-171). Who uploads and writes the feed is open (OD-W33 of the work plan). Not built: task B8 of [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md).
- **UPD-008.** The hub must write `latest.json` only after it has verified all files of the job (BLD-064 to BLD-066) (changed by R-107).
- **UPD-009.** Each `latest.json` must list only the platform keys of its own target. A target that did not build keeps its older feed (changed by R-107).
- **UPD-010.** Each release must have versioned updater files, stable-named files for people (`Anima.dmg`, `Anima-x86_64.AppImage`) and a `SHA256SUMS` file.
- **UPD-011.** The macOS builder must verify the bundle with `codesign --verify --deep --strict` and must verify that `lipo -archs` gives `x86_64` and `arm64`. After notarization it must verify the app and the DMG with `xcrun stapler validate` (BLD-085, R-116).
- **UPD-012.** Only the operator makes the updater key pair and installs the private key and its password as the hub's secret files `updater_key` and `updater_key_password`. Agents must not read the private key file. The operator must keep a backup of the private key: if it is lost, each installed app must be installed again by hand (changed by R-107 and R-117).

Update safety. UPD-013 and UPD-014 are approved as changed (R-NEW-updatesafety, OD-63 option D). They are not built. OD-64 is decided: UPD-003, UPD-004 and UPD-005 change (R-NEW-updateatrestart). Source: the agent multiplexer sweep of 2026-11-28 (the vault note Ideas from Agent Multiplexers, item 29).

- **UPD-013.** Before the app restarts for an update, the banner of UPD-004 must say what the restart stops on this computer. The list comes from the same rule as the exit of the desktop shell (`on_run_event` in `apps/desktop/src-tauri/src/desktop.rs`), so that the banner and the exit agree: the number of live sessions (RA-034) that are open in this window, or, when this computer runs the hub as a background program of the app, the number of all live sessions of the hub and that the hub stops for the restart (ROL-020); a build step that runs, which the restart cancels (BLD-026); the device link of this computer, when the app runs it; and, on a Mac with Apple silicon, a remote desktop that this Mac hosts. It must also say that agent threads that the daemon runs continue, because the daemon is a different program and the holder keeps them (THR-113 of [agent-threads.md](../proposals/agent-threads.md)). When the restart stops nothing, the banner says nothing more than UPD-004. The app must not restart when the person did not select "Restart to update" (UPD-003). Approved as changed (R-NEW-updatesafety, OD-63).
- **UPD-014.** When the window of the app does not finish its start in a set time, or after a set number of starts in a row that did not finish, the desktop shell must show a local page of its own in place of the main window. The task sets the time, the number and what a finished start is. The page must need no hub and no script of the client. It must give the version, the cause in one line and the buttons "Check for updates", "Restart", "Open logs" and "Quit". The shell itself does "Check for updates" on this page, not the client: today the client does the check (`apps/client/src/lib/desktop/updater.ts`), and a client that cannot start cannot do it. The details of the error are behind a control that the person opens. The page must not show a credential or session content (LOG-007). The client is built into the program (`apps/desktop/src-tauri/tauri.conf.json`), so a file of the client that does not load is not the expected cause of a failed start. Approved as changed (R-NEW-updatesafety, OD-63).

Evidence for UPD-013, UPD-014 and OD-64. Today the banner says only that the version is installed and gives "Restart to update" (`apps/client/src/lib/updates/UpdateBanner.svelte:21-28`). A search of `apps/desktop/src-tauri/src` found no local page for a failed start. The app calls `downloadAndInstall` (`apps/client/src/lib/desktop/updater.ts:67-77`), which R-NEW-updateatrestart changes; the updater plugin 2.14.1 in use has `download` and `install` as separate calls. Sources: HumanLayer counts the sessions that an upgrade stops before it asks (`apps/riptide-ui/src/hooks/live-queries/useUpgradeAffectedSessionCount.ts@fb899cd:6-12`; Apache-2.0; an idea); Emdash shows a local recovery page with "Check for updates", "Restart", "Open logs" and "Quit" (`apps/emdash-desktop/src/main/host/recovery/recovery.html@c876989:95-107`; Apache-2.0; an idea, no copy); Vibe Kanban downloads the update first and installs it only at the restart, and its comment names tauri-apps/tauri#13047 (`crates/tauri-app/src/main.rs@80b5ab4:249-256, 405-430, 470-490`; Apache-2.0; an idea). R-NEW-updatesafety (OD-63, 2026-12-02): at the exit, the desktop shell also cancels a build step that runs, stops the device link of this computer and, on Apple silicon, closes a remote desktop that the Mac hosts (`apps/desktop/src-tauri/src/desktop.rs:170-187`); the list of live sessions of the client holds each live session of the hub, for each operator (`apps/client/src/lib/sessions/live/api.ts:6-21`); the check for an update runs in the script of the client (`apps/client/src/lib/desktop/updater.ts:61-63`); and the client is built into the program (`apps/desktop/src-tauri/tauri.conf.json:8`). More sources: Orca names what a restart stops from the rule of its own quit (`src/main/runtime/hosts/management/update-restart-impact.ts@0ac67a2:5-11`; MIT; an idea); Emdash counts the starts that did not finish, runs a timer on each start, and shows its recovery window in place of the main window (`apps/emdash-desktop/src/main/bootstrap/index.ts@c876989:36-55`; Apache-2.0; an idea). Not verified: whether tauri-apps/tauri#13047 affects the Tauri version of Anima, and whether an install on macOS while the app runs can damage the running bundle.

Clients that are older than the hub. UPD-015 and UPD-016 are approved as changed (R-NEW-oldclient, OD-68 option D). They are not built. UPD-015 waits for ROL-061 (OD-ROL-19 of [daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md)). Source: the agent multiplexer sweep of 2026-11-28 (the vault note Ideas from Agent Multiplexers, item 29).

- **UPD-015.** A desktop application below the lowest client version that the hub gives (ROL-061 of [daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md)) must show "Update required" and the button "Check for updates" (UPD-006) in place of the screens that fail. It must not show a list of errors. When the lowest version that the hub gives is above the version of this client, the client must not give the advice "Update the hub" for an error of an unknown field (`apps/client/src/lib/hub/error.ts`): that advice is right only when the hub is the older one. What `anima` below that version does is CMD-042 of [cli-mcp-plan.md](../plans/cli-mcp-plan.md). UPD-015 waits for ROL-061 and for the ruling on the change of K1 that ROL-061 needs (CON-001). Approved as changed (R-NEW-oldclient, OD-68).
- **UPD-016.** The web client must compare the build of the open page with the build that the hub serves now, in `/_app/version.json` (the file that SvelteKit writes at each build, and that the hub serves with no cache, `crates/hub/src/routing/web_client/headers.rs`), when the page comes to the front, when the network comes back and when a file of the page does not load. It does not use a version of the hub (ROL-051): the hub does not give one. The name of the build is the version of the release, so that the notice can give it. When the hub serves a different build, the page must show the notice "Anima <version> is available" with the button "Reload". It must not reload by itself, so that the person loses no text that they typed. One reload is permitted: when a navigation that the person started fails because the build changed, SvelteKit loads the new page in full, and the page changes anyway. This is not a check of the feed (UPD-001). Approved as changed (R-NEW-oldclient, OD-68).

Evidence for UPD-015 and UPD-016. No requirement gives a lowest client version (a search of `docs/spec`, `docs/plans` and `docs/proposals` at 9491da4dd). The hub reads `index.html` of the web client at its start and each other file of it at each request (`crates/hub/src/routing/web_client.rs:43-60`), and no notice tells an open page that those files changed. R-NEW-oldclient (OD-68, 2026-12-02): the client gives "This hub is older than this application. Update the hub to use this." for each error of an unknown field (`apps/client/src/lib/hub/error.ts:65,107`), also when the client is the older one; the API gives no version of the hub, only `daemonVersion` of a device (`contracts/schema.graphql:398`), and `/health` gives `ok` (`crates/hub/src/routing/graphql.rs:93-96`); the web client has the version `0.0.0` (`apps/client/package.json:4`); and SvelteKit loads the new page in full when a navigation fails after a new build (`@sveltejs/kit`, `src/runtime/client/client.js:1355-1358`). RLS-009 of [release-four-platforms.md](../proposals/release-four-platforms.md) is a related rule: it is a window of compatibility for a mobile application, not a lowest version. Sources: Agent Orchestrator keeps a lowest desktop version and asks for an update below it (`frontend/src/main/desktop-version-floor.ts@e04c206:1-30`; Apache-2.0; an idea: it reads the version from a file on GitHub, and here the hub gives it); Agent of Empires compares the build of the open page with the build that the server serves and shows a notice (`web/src/hooks/useDashboardUpdate.ts@e244b84:6-50`; MIT; an idea). A port keeps the licence and the notice of its source.

### 3.10 Builds

Anima builds its own desktop releases. The hub keeps a build queue. Operator computers on the VPN do the builds. No machine of GitHub builds a release (R-005, R-107). A workflow of GitHub Actions can build a release on a machine of the operator, as a runner for one job (R-171). The job of that workflow signs the updater file with the updater key, which is a secret of GitHub (R-173, which amends R-117 and R-171); who publishes is open (OD-W33 of the work plan). Not built: task B8 of [projects-and-builds-plan.md](../plans/projects-and-builds-plan.md). The requirements of this section are the Builds path, where the hub signs (R-117).

```text
operator: Builds view ─► "Release 0.1.12" ─► hub: one job for each target, state queued
                                                       │
builder (operator computer, VPN) ── polls ── claimBuild(own platform) ◄┘
   │  claimed ─► building: fetch commit, check it is on main, run the gates, tauri build, sign
   │  uploading: hub gives presigned R2 URLs for this job's files only ─► PUT to R2
   ▼
hub: GET each file from releases.anima.ing (200, SHA-256, signature) ─► write <target>/latest.json ─► published
                                                                                   │
desktop app ── GET https://releases.anima.ing/{{target}}-{{arch}}/latest.json ◄────┘
```

| Item | Decision |
| --- | --- |
| Trigger | The operator selects "Release" in the Builds view. The hub does not poll GitHub and has no webhook. |
| Commit | The hub reads the head of `main` from the public GitHub API when the operator opens the release form. The operator sees the commit and confirms it. |
| Version | The operator types it. The form proposes the highest released version with the patch number plus 1. Do not commit version changes. |
| Targets | `linux-x86_64` (AppImage), `darwin-universal` (app and DMG, built on an Apple Silicon Mac), and `windows-x86_64` (NSIS installer; WIN2). |
| Builder | A desktop app with "Build releases on this computer" on. Off by default. |
| Storage | Cloudflare R2 bucket `anima-releases`, served at `https://releases.anima.ing` |
| Upload credential | A presigned R2 `PUT` URL for each file of one job. It expires after 15 minutes (changed by R-108). |
| Updater endpoint | `https://releases.anima.ing/{{target}}-{{arch}}/latest.json`. Tauri 2 replaces `{{target}}` with `linux`, `darwin` or `windows` and `{{arch}}` with `x86_64`, `aarch64`, `i686` or `armv7`. |

Reasons for the trigger: a release is a deliberate operator act. A poll would build each push to `main` and run the gates each time on an operator computer. A poll also needs a GitHub rate-limit budget. Section 11 OD-12 records the later option.

#### 3.10.1 Jobs

A release has one job for each selected target. A job has these fields: target, commit (40 hex characters), version, state, log, attempts, the claiming builder, the lease end and the time of each state change.

```text
queued ──► claimed ──► building ──► uploading ──► published
  ▲  │        │           │            │
  │  │        └───────────┴────────────┴──► failed
  │  └──► cancelled (operator)
  └──── lease ends (attempts < 3) ── claimed, building or uploading
```

- **BLD-001.** The operator must start a release from the Builds view with "Release <version>". The hub must make one job in state `queued` for each selected target.
- **BLD-002.** The hub must refuse a release whose version is not more than each published version of each selected target. A version is never built twice for one target.
- **BLD-003.** A builder must claim only a job whose target its platform can build. `linux-x86_64` needs Linux on x86_64. `darwin-universal` needs macOS on aarch64. `windows-x86_64` needs Windows on x86_64 (WIN2, operator 2026-11-20).
- **BLD-004.** A claim must be atomic. Two builders must not claim the same job.
- **BLD-005.** A claim gives the builder a lease of 90 seconds. The builder must report at least each 15 seconds. Each report extends the lease to 90 seconds from the report.
- **BLD-006.** When a lease ends without a report, the hub must put the job back to `queued` and add 1 to its attempts. After 3 attempts the job must go to `failed` with the reason "builder stopped 3 times".
- **BLD-007.** A queued job must wait with no time limit until a matching builder claims it. The Builds view must show "Waiting for a <target> builder" when no matching builder is online.
- **BLD-008.** The operator can cancel a job in `queued`. A job in another state cannot be cancelled; the operator can turn the builder off instead.
- **BLD-009.** The pure job rules (permitted state changes, lease end, platform match, next version) must take the time as a parameter (CQ-021).
- **BLD-010.** A builder must report each state change. The hub must refuse a report from a builder that does not hold the lease, and a state change that the diagram does not permit.

#### 3.10.2 Builders

- **BLD-020.** The Settings page must show a "Builds" row in the desktop app: the toggle "Build releases on this computer", the platform and the builder state. The toggle is off by default (changed by R-117).
- **BLD-021.** When the operator turns the toggle on, the client must call `enrolBuilder` with the operator's session. The hub must record the builder with its name, platform and VPN address, and return a builder token.
- **BLD-022.** The builder token must be different from the operator access token. It must permit only the builder operations: claim, report, upload URLs. It must expire after 180 days (the VPN client key period, VPN-003).
- **BLD-023.** The client must keep the builder token in the operating system key store (CLI-003). The hub must keep only a hash of it.
- **BLD-024.** The hub must refuse a builder request from an address other than the VPN address recorded at enrolment.
- **BLD-025.** Turning the toggle off must revoke the builder token on the hub and delete it from the key store. The Settings page must list all builders and let the operator revoke each one.
- **BLD-026.** The builder runs inside the desktop app while the app runs. The client holds the builder loop (`$lib/builds/`). The Tauri shell holds only the OS work: child processes, the key store and file upload (REPO-003; changed by R-117).
- **BLD-027.** The shell must expose fixed build steps, not a general command runner. The web view can ask for "check out commit C", "run the gates", "bundle target T at version V", "upload file F to URL U". It cannot name a program. The builder signs nothing; the hub signs the updater file (changed by R-117).
- **BLD-028.** Before the builder claims a job, it must check its tools: git, bun, Rust, Go, PostgreSQL 17 (R-009) and the Tauri system packages (changed by R-117; Go added 2026-11-16, task R3 of the projects and builds proposal). The Settings row must name each missing tool. A builder with a missing tool must not claim.
- **BLD-029.** A builder runs one job at a time. It connects out to the hub over the VPN. It needs no open port and no GitHub runner. A runner for one job on a machine of the operator is a second kind of builder; it is work of `anima-daemon` and not of this builder (R-171, PRO-039).

#### 3.10.3 The build

- **BLD-040.** The builder must use its own clone of `https://github.com/TheArctesian/anima.ing.git` in the app data folder (the repository's name since the rename; changed 2026-11-16, task R1 of the projects and builds proposal). It must fetch, then check out the job commit with a clean tree.
- **BLD-041.** The builder must refuse a commit that is not an ancestor of `origin/main` (`git merge-base --is-ancestor`). GitHub serves fork commits through the main repository, so a commit hash alone is not proof.
- **BLD-042.** The builder must run `bun run gates` with `DATABASE_URL` unset and `BASE_REF` set to the job commit. A gate failure makes the job `failed`.
- **BLD-043.** The builder must compile with `tauri build --no-bundle` and the version in `--config`. Then it must bundle: `--bundles appimage` on Linux, `--bundles app,dmg` with `--target universal-apple-darwin` on macOS.
- **BLD-044.** The build steps must run with no secret in their environment: no builder token, no hub token, no upload URL. Build scripts, `build.rs`, proc-macros and npm packages run in these steps. The builder holds no updater key (R-117).
- **BLD-045.** The hub must sign the updater file. It opens the key from the secret files `updater_key` and `updater_key_password` (`ANIMA_UPDATER_KEY_FILE`, `ANIMA_UPDATER_KEY_PASSWORD_FILE`; SEC-004) once at start and holds it in memory that is cleared on drop. The key, its password and its seed must never go to a log, an error, `Debug` output, the database or the bucket (LOG-007). If a file is absent or unreadable, the key does not open, or its public key is not `ANIMA_UPDATER_PUBLIC_KEY`, publishing is off with a fixed reason and the hub still starts. The password file is empty when the key was made with no password; a wrong or missing password file turns publishing off (CR-26). The builder signs nothing (changed by R-117).
- **BLD-046.** The signature must have the format that `tauri-plugin-updater` verifies, with the version in the trusted comment (`requireSignedVersion`, UPD-002). The hub signs exactly the bytes it verified (BLD-064), then checks the signature with `ANIMA_UPDATER_PUBLIC_KEY` over a second signed `GET` pinned to the same `ETag`, before it writes anything public (changed by R-117).
- **BLD-047.** On macOS the builder must verify the bundle as UPD-011 states.
- **BLD-083.** On macOS the builder must sign with the Developer ID Application identity that `bundle.macOS.signingIdentity` in `tauri.conf.json` names. The identity must be in the login keychain of the builder computer. A builder whose keychain does not have that identity must not claim a macOS job (R-116).
- **BLD-084.** After the bundle step, the macOS builder must notarize the DMG with `xcrun notarytool submit --keychain-profile anima-notary --wait`, then staple the ticket to the DMG and to the app with `xcrun stapler staple`. The Apple credentials stay in the keychain profile; no Apple password, key or token may be in a step's environment, a file the builder writes, a log or the hub (BLD-044, R-116).
- **BLD-085.** The builder must make the updater file from the stapled app, so an updated app opens with no Gatekeeper check over the network. A notarization that Apple does not accept fails the job, with Apple's status in the log (R-116).
- **BLD-048.** The builder must send the log of each step to the hub in parts, with each report. The hub must keep at most the last 2 MB of each job log.
- **BLD-049.** Build logs must obey LOG-007. The builder must remove the builder token, upload URLs and key material from each line before it sends it. The hub must apply the event-log redaction (`events/redaction`) before it stores a line.

#### 3.10.4 Publishing

```text
releases.anima.ing/
├── linux-x86_64/latest.json                         no-cache            hub
├── linux-x86_64/0.1.12/Anima_0.1.12_amd64.AppImage  public, max-age=3600 builder
├── linux-x86_64/0.1.12/SHA256SUMS                   public, max-age=3600 builder
├── darwin-universal/0.1.12/Anima_0.1.12_universal.dmg (and .app.tar.gz)  builder
├── Anima-x86_64.AppImage                            no-cache            hub copy (stable name)
└── Anima.dmg                                        no-cache            hub copy (stable name)
```

- **BLD-060.** In `uploading`, the hub must give the lease holder one presigned `PUT` URL for each file of the job. Each URL names one object key under `<target>/<version>/`, fixes its `Cache-Control`, and expires after 15 minutes. The hub must keep the latest expiry of the job's URLs (changed by R-108).
- **BLD-061.** The hub must not give a builder the R2 account token, an R2 API key, or a URL for `latest.json` or a stable name.
- **BLD-062.** The hub must sign upload URLs with an R2 API token that has "Object Read & Write" on the bucket `anima-releases` only. The hub must read it from a Docker secret (SEC-004 rules apply) and must not log it.
- **BLD-063.** The builder must upload the unsigned versioned updater file, the DMG on macOS, and `SHA256SUMS`, which the desktop shell builds from the bundle record (D-28; changed by R-108). Then it must report `uploaded` with the SHA-256 of each file and the proposed feed (made with `buildFeed` from `feed.ts`), whose entries have a URL and no signature (changed by R-117).
- **BLD-064.** The hub must start these checks only after every upload URL of the job has expired. It must read each file from the R2 bucket itself with a signed S3 `GET`, and keep its `ETag`. Each file must have the reported size and SHA-256. Each file must also answer 200 at `https://releases.anima.ing`; the bytes of that answer prove nothing, because a cache may hold older ones. The hub then signs the updater file (BLD-045, BLD-046) and writes `<file>.sig` beside it under `<target>/<version>/`. `ANIMA_UPDATER_PUBLIC_KEY` must equal `plugins.updater.pubkey` in `tauri.conf.json`. Without that key the hub publishes nothing (changed by R-108 and R-117).
- **BLD-065.** The hub must check the proposed feed: the job version, only the platform keys of the job target, and URLs under `https://releases.anima.ing/<target>/<version>/`. The hub must refuse any other feed.
- **BLD-066.** When the checks pass and the `.sig` is written, the hub must fill each feed entry's `signature` with it, then copy the file to its stable name with R2 `CopyObject` and `x-amz-copy-source-if-match: <ETag>` (UPD-010). An answer of 412 fails the job. Then the hub must write `latest.json` with `Cache-Control: no-cache` last. Then the job is `published` (changed by R-108 and R-117).
- **BLD-067.** For `darwin-universal`, the hub writes the same feed to `darwin-aarch64/latest.json` and `darwin-x86_64/latest.json`, because the bundle is universal.
- **BLD-068.** The hub must write the macOS feed for a published macOS job, because every macOS build has Developer ID signing and notarization (BLD-083 to BLD-085; changed by R-116).
- **BLD-069.** The hub must not write a feed whose version is lower than the published feed of that target. Rollback is a manual act (Section 3.9).
- **BLD-070.** If a check fails, the job must go to `failed` with the reason. The hub must not write `latest.json`. The older feed stays.
- **BLD-086.** After a Builds job publishes, the hub must keep the files and signatures of the 3 newest published versions of its target and any version a live feed names. It must delete only the files and updater signature of older published Builds jobs. It must record each completed removal and keep the job published for BLD-069 and D-27. A delete fault must be logged without failing the publish. The next publish of the target tries again (R-471).

#### 3.10.5 In the app

- **BLD-080.** The navigation bar must have a "Builds" item in the desktop app. The Builds view must list releases, newest first, with the state of each job and its time in that state.
- **BLD-081.** Selecting a job must show its log. The log of a job that is not finished must update through a subscription (API-002).
- **BLD-082.** The hub must write the release, the cancellation and each builder enrolment and revocation to the audit log (LOG-005). It must write each published and failed job to the event log.

### 3.11 Installation

The operator's rule (operator, 2026-11-13): "Instalation is either dmg or app img that is installed". This section is about the operator's computer. The hub is not installed this way: it is a Docker image (Section 3.4).

| Platform | Artefact | Stable name (UPD-010) | Contains |
| --- | --- | --- | --- |
| macOS, universal | Disk image (`.dmg`) | `Anima.dmg` | The desktop application `Anima.ing.app`. The `anima` program, universal, in `Anima.ing.app/Contents/MacOS/anima` (INS-002). |
| Linux, x86_64 | AppImage | `Anima-x86_64.AppImage` | The desktop application. The `anima` program in `usr/bin/anima` of the AppImage (INS-002). |

The macOS application is `Anima.ing.app`: Tauri makes the name from `productName` (OD-W19, operator, 2026-11-16). The file names of a release stay `Anima*` (UPD-010); the macOS updater file stays `Anima.app.tar.gz` and contains `Anima.ing.app`.

Built state: the release record in [releases.md](../procedures/releases.md) holds what is published. INS-002 to INS-007 are built (merge `a6ba6b19`, 2026-11-13). The builder puts the `anima` program in both artefacts, and Settings > Updates > Command line tool puts it on the `PATH`. The check of the signature, the notarization and the update on a real release is row REL-1 of [need-human-testing.md](../need-human-testing.md) (OD-16 to OD-18).

- **INS-001.** The operator must install Anima from the disk image on macOS or from the AppImage on Linux. The Windows local trial installs with a per-user NSIS installer (WIN1, operator, 2026-11-20). There is no other installation path for the desktop application. The command line alone is the one exception: it can also be installed with Homebrew or with Cargo (INS-010, INS-011). The command line from the desktop application stays as INS-002 to INS-007 say. (operator, 2026-11-13; the exception: operator, 2026-11-18, R-151)
- **INS-002.** Each artefact must contain the `anima` program beside the desktop application. The two must come from the same commit and must have the same version. Thus there is one download for the desktop application. The formula and the crate hold the same program at the same version (INS-012). (Built: the bundle step of the builder builds `anima` from the job commit, puts it in `apps/desktop/src-tauri/binaries/` and gives `bundle.externalBin: ["binaries/anima"]` to `tauri build` and `tauri bundle`. A missing file fails the build. `src/builder/sidecar.rs`.)
- **INS-003.** `anima --version` must print the version of the desktop application that contains it. (Built; Section 11, OD-17.)
- **INS-004.** On macOS, the Settings page of the desktop application must offer "Install the command line tool". The application must propose a directory that is on the operator's `PATH`. The operator must confirm the directory. Then the application must make a link named `anima` in that directory. The link must point to the `anima` program inside the installed application. (Built: `apps/desktop/src-tauri/src/command_line/`. The application refuses to make the link when it runs from the disk image or from a translocated path, and tells the operator to move it to Applications first.)
- **INS-005.** On Linux, the AppImage must offer the same function. An AppImage is one file that mounts itself, so a link into it is not possible. The application must write a small launcher named `anima` in the directory that the operator confirms. The launcher must start the `anima` program of the AppImage file. It must pass the arguments, standard input, standard output, standard error and the exit code without a change. (Built; Section 11, OD-18. The AppImage itself is not built and tested on a Linux computer yet.)
- **INS-006.** The "Command line tool" row must be in the Updates section of the Settings page, in the desktop application only. It must show the state in words: not installed, installed with its path, or not valid with the cause. It must have a "Remove" button, which deletes only the link or the launcher that the application made. The application must not replace a file that it did not make, unless the operator confirms. (Built. The application never replaces such a file: it says what is there, and the operator moves or deletes it. It replaces only a link or launcher that an Anima application made for another app path.)
- **INS-007.** An update of the desktop application (UPD-002, UPD-003) must replace the application and the `anima` program together. After the update, the link or the launcher must work with no new step by the operator. The updater file must contain the `anima` program, and the hub signs that file (BLD-045, BLD-046). (Built: the macOS updater file is the archive of the stapled app, and the Linux updater file is the AppImage, so each contains `anima`. Not verified with a real update; Section 11, OD-16 and OD-18.)
- **INS-008.** There is no package manager channel for the desktop application, for `anima-daemon` or for `anima-hub`. Do not plan a cask, an apt repository or a different channel for them. The only package manager channels are the Homebrew formula and the crate of the command line alone (INS-010, INS-011; R-151). Whether `anima-daemon` joins them is open (OD-23).
- **INS-009.** The link and the launcher are operating system work. The Tauri shell must do them (REPO-003). The shell must not ask for, read or keep an administrator password. If the directory needs more rights, the operating system asks the operator. (Built: the shell proposes the first of `~/.local/bin`, `~/bin` and `/usr/local/bin` that exists, that this user can write and that is on the `PATH`. It reads the `PATH` from the operator's login shell (`-l`, 5 seconds) and from its own environment. When no folder agrees, it proposes `~/.local/bin`, makes it, and shows the line `export PATH="$HOME/.local/bin:$PATH"` for the shell profile. It never edits the profile and never asks for more rights.)
- **INS-010.** The command line alone must install with Homebrew: `brew install` of a formula named `anima`. The formula must install the `anima` program and nothing else. It must not install the desktop application or the daemon. Decided (R-217, R-218; proposed with R-151): the formula lives in a tap of the operator's GitHub account, `TheArctesian/homebrew-anima`. The formula downloads a standalone `anima` file of the release, for macOS universal or Linux x86_64, from the release host. The formula checks the SHA-256 of that file against the release record (ROL-003) before it installs the file. Homebrew's own repository is not planned. (Not built. No release publishes a standalone `anima` file: `anima` is only inside the disk image and the AppImage. Tasks R8b and R8c.)
- **INS-011.** The command line alone must install with Cargo: `cargo install anima-cli` must build and install the program `anima`. The binary of the package `anima-cli` is `anima`. `anima-cli` is the only published crate of this repository, and it must depend on no crate that is not on crates.io. Its `publish = false` must be removed for this package only. The package must build from its own files. It must hold a copy of the schema of K1 that a gate compares with K1, so K1 stays the only source (R8a). The crate name `anima` is taken on crates.io by a build tool of 2016. The Marketing Bot reported `anima-cli` free on 2026-11-18; this is not verified. The operator publishes the first version himself, because a published version can be yanked but not deleted. (Not built. Task R8a, then R8d.)
- **INS-012.** A release must give the formula and the crate the same version and the same commit as the signed release (as INS-002). `anima --version` must print that version from the disk image, from Homebrew and from Cargo (INS-003). Cargo does not set `ANIMA_VERSION` (OD-17). So the version in `Cargo.toml` of `anima-cli` must equal the release version when the operator publishes the crate. A check must fail when the two differ (R8a). Today the workspace version is `0.1.0` and the releases are `0.2.x`. The release workflow publishes the formula and the crate after the desktop application of the same version is public, and it writes the release version into the package when it builds the crate, so no commit holds that version (R-219; the sentence before, on the version in `Cargo.toml`, is thus true for the package that is published, not for the repository). A newer version comes from the channel that installed it: `brew upgrade` or `cargo install --locked --force anima-cli`. The Updates section of the Settings page does not update a command line that it did not install (INS-006). (Built in task B8h of the projects and builds plan, behind the switches `ANIMA_PUBLIC_RELEASES` and `ANIMA_PUBLIC_CLI`; not run. HT-041 is the check.)
- **INS-013.** The command line installed alone must work with no desktop application on the computer. It must find its hub as CMD-013 and CMD-015 say: `--hub`, `ANIMA_HUB`, a saved context, then `https://hub.anima.ing`. It must sign in as CMD-010 to CMD-012 say: `anima auth login`, or `anima auth login --with-token` with an API key. It must keep the token in the key store, or in a file with mode `0600` where there is no key store. When it cannot reach a hub, it must name the address it tried and say how to set another (`--hub`, `anima context add`). Another `anima` can be on the `PATH` (the link or launcher of INS-004 and INS-005). Then INS-006 stays: the application replaces no file that it did not make. (Built: `crates/anima-cli`. It needs a reachable hub and a sign-in, and no other program.) A hosted hub has no user name and password. So `anima auth login` does not sign in there. This case is open (OD-25). On Linux, building with Cargo can need the system libraries of the key store (libdbus and pkg-config). This is not verified; task R8a checks it. (Section 3.11 of this specification is the owner.)

The command line alone has two more channels, the Homebrew formula and the crate (INS-010 to INS-013, R-151). They are not artefacts of the table above, and they do not change the two rows of it. The metrics daemon `anima-daemon` keeps its own install path (MET-019, MET-024). A device that runs `anima-daemon` does not need the desktop application or the `anima` program.

### 3.12 Marketing website

The operator's rule (operator, 2026-11-13): "we also need to make a marketing website with the install links". Built state: the source is built and is not deployed. It is in a repository of its own, `anima-site` (operator, 2026-11-13); it was first built in `apps/site/` of this repository and then moved. SITE-001 to SITE-010 and SITE-012 are built. `apps/site/vercel.json` is the static Vercel configuration (SITE-011). The domain is open (OD-20).

- **SITE-001.** Anima must have a small public website. Its purpose is to say what Anima is and to give the install links. (operator, 2026-11-13)
- **SITE-002.** The website must give one install link for each artefact of INS-001. Each link must use the stable name on the release host: `Anima.dmg` and `Anima-x86_64.AppImage` (UPD-010, BLD-066, DNS-007). Thus a link always gives the newest published release, with no change to the website.
- **SITE-003.** The website must show the version of each artefact and a link to the `SHA256SUMS` file of that version. It must take the version from the `latest.json` feed of the target, the same feed that the updater reads (UPD-008, BLD-066, BLD-067). It must not keep a version number in its source. (Section 11, OD-19.)
- **SITE-004.** The website must tell the operator how to verify a download. For macOS: the disk image has a Developer ID signature and is notarized (BLD-083, BLD-084). For Linux: compare the SHA-256 of the file with `SHA256SUMS`.
- **SITE-005.** The website must give the install steps for each platform in plain words. It must say that the application needs a hub that the operator runs.
- **SITE-006.** The website is the only public part of Anima, except the webhook receiver (OD-E15) and the public path of the hub for status pages, short links and the intake (R-241, SEC-008). The rest of the hub stays off the public internet (SEC-008, NET-003, DNS-005). The website must not link to the hub, must not show the address or the name of a hub, and must not send a request to a hub.
- **SITE-007.** The website must be static files only. It must have no account, no sign-in, no form, no cookie and no server code.
- **SITE-008.** The website must not load a script, a font, an image or a style from a third party. It must have no tracker. The one exception is Vercel Web Analytics (Section 11, OD-21): its script must be loaded from the origin of the website, with no inline script, and it must set no cookie. The Content-Security-Policy must keep `script-src 'self'` and `connect-src 'self'`. It must include its font files, as UI-017 states for the client.
- **SITE-009.** The website must take its colours, spaces, font sizes and motion values from the design tokens (TOK-001, UI-001). It must obey the rules of Section 5 that apply to a web page: contrast (UI-002, UI-004), status not by colour only (UI-003), target size (UI-013), `rem` sizes (TOK-020), keyboard access with a visible focus ring, reduced motion (MOT-040) and `prefers-contrast` (MAT-006).
- **SITE-010.** The source of the website must be in a repository of its own, `anima-site` (operator, 2026-11-13). It must not contain the GraphQL client code of `apps/client/`. It keeps a copy of the design tokens, the fonts and the logo of the client; when one of these changes, the copy must change too.
- **SITE-011.** The host of the website is Vercel (operator, 2026-11-13, OD-20). The domain name is not decided. The operator must confirm each change to the Cloudflare account, the `anima.ing` zone or a different cloud account (DNS-008, VPS-005). The project must be static (`apps/site/vercel.json`): no function, no rewrite and no secret.
- **SITE-012.** The website must say nothing about a paid hosted option until the operator decides the text (Section 11, OD-22).

### 3.13 Stay awake

A hub on the operator's computer does no checks while that computer sleeps. The desktop application has a "Stay awake" control for this. The work record is [s8-stay-awake-tasks.md](../plans/one-click/s8-stay-awake-tasks.md) (one-click plan S8; operator ruling OR-8, 2026-11-14).

Built state: AWK-001 to AWK-007 are built in `apps/desktop/src-tauri/src/stay_awake/` and `apps/client/src/lib/stay-awake/`. The lid-closed level, a run of 8 hours and each Linux function are not verified on a real computer; the work record lists these checks.

- **AWK-001.** The control must have three states: off, "Keep awake" and "Keep awake with the lid closed". The application must save the state and apply it when it starts.
- **AWK-002.** "Keep awake" must stop idle sleep of the computer. The display can sleep. It must need no administrator rights. (Built: on macOS the shell runs `caffeinate -i`, which holds a power assertion. On Linux it runs `systemd-inhibit --what=sleep`.)
- **AWK-003.** "Keep awake with the lid closed" must keep the computer on when the operator closes the lid. It must never be a default. On macOS it needs one set-up step that the operator starts, and the operating system asks for the administrator password (INS-009). The operator can remove the set-up. (Built: the set-up step lets this user run only `pmset -a disablesleep 0` and `pmset -a disablesleep 1`. On Linux the shell holds a `handle-lid-switch` inhibitor and needs no set-up. On KDE Plasma the desktop decides the lid, so the application does not offer this state.)
- **AWK-004.** The control must be in the Settings page and in the menu bar or tray item of the desktop application. The two must always show the same state.
- **AWK-005.** When this computer is the hub and the control is off, the application must tell the operator that the checks stop during sleep. (Built: the client takes a hub at a loopback address as this computer. The first-run flow of the in-app hub must use the same rule.)
- **AWK-006.** The operator can set a battery level. On battery power below that level, the application must hold the control off and must say so. It must start the control again when mains power returns. The default is no level.
- **AWK-007.** When the application stops, the computer must return to its sleep behaviour from before. This includes a stop by a failure. The application must not change a sleep setting that a different program made. When the hub runs as a service of its own, the same rule applies to the stop of that service.
- **AWK-008.** When the application cannot hold the state that the operator chose, it must hold the highest state that it can and must show the cause.

Stay awake while agents work. AWK-009 to AWK-013 are approved (R-NEW-agentawake, OD-61 option A). They are not built. They are a second hold beside the Stay awake control: the daemon holds it for agent work, also on a computer with no desktop application. Source: the agent multiplexer sweep of 2026-11-28 (the vault note Ideas from Agent Multiplexers, item 17).

- **AWK-009.** While a thread that the daemon runs is in the state Starting or Working (the run states of [agent-threads.md](../proposals/agent-threads.md)), the daemon must stop idle sleep of its computer. The display can sleep. A sleep that the person starts, for example with the lid or from a menu, must still occur. The hold must need no administrator rights. Approved (R-NEW-agentawake, OD-61).
- **AWK-010.** The setting "Keep awake while agents work" must have three values: "Never", "On mains power" and "Always". The default is "On mains power". With "On mains power", the daemon holds only while the power source is mains (the power state of MET-032). A computer with no battery is on mains power. When the daemon cannot read the power source, it does not hold and says why. Approved (R-NEW-agentawake, OD-61).
- **AWK-011.** The daemon must release the hold a set time after the last such thread leaves the states Starting and Working. The default time is 2 minutes, so that a short pause between two turns does not release the hold and take it again. A change of the setting applies at once. Approved (R-NEW-agentawake, OD-61).
- **AWK-012.** The hold must end with the daemon process, also at a stop by a failure: on macOS, `caffeinate -i -w <process of the daemon>`; on Linux, an inhibitor lock of systemd-logind that the daemon process holds. The daemon must change no sleep setting (AWK-007). The hold is separate from the Stay awake control of the desktop application: each one holds its own lock, and the end of one does not end the other. Approved (R-NEW-agentawake, OD-61).
- **AWK-013.** The hub must give the setting and the state of the hold of each device (held or not held, the cause, the number of threads) in its API, in `anima device get` and in the MCP tool of the device (`anima_device_get`). A command and an MCP tool change the setting (CMD-030; [cli-mcp-plan.md](../plans/cli-mcp-plan.md) Section 15 reserves the names). The client shows the state on the Overview of the device and in the tray item of the desktop application (CLI-006). Approved (R-NEW-agentawake, OD-61).

Evidence for AWK-009 to AWK-013. Today only the desktop shell holds sleep: `apps/desktop/src-tauri/src/stay_awake/hold.rs:112-141` runs `caffeinate -i -w <process>` on macOS and `systemd-inhibit --what=sleep` on Linux (line 139). The daemon has no hold. The daemon already reads the power source (`crates/daemon/src/readers/hardware/linux.rs:38`, `crates/daemon/src/readers/hardware/macos.rs:64-65`) and its core links the crate `power` (`crates/daemon-core/Cargo.toml:20`). The run states are in `crates/agent-threads/src/control.rs:356-367`. Clash with an approved requirement: MET-002 said "The SSH collector and the daemon must only read values on the device. Neither must change the device." (R-084, R-139, R-344), and R-115 lists "anything that changes a device" as not taken. A hold of sleep changes how the computer behaves. R-NEW-agentawake adds the exception to MET-002 for this hold, and it permits the change of `contracts/daemon-push.md` (K8) and of K1 for the setting and the state (CON-001). Source: VS Code holds idle sleep while a chat works, with the values "never", "always" and "whenPluggedIn" (the default), and releases 2 minutes after the last turn (`src/vs/platform/agentHost/node/agentHostKeepAwake.ts@5b559f5:17-55`, `src/vs/platform/agentHost/common/agentHostSchema.ts@5b559f5:745-761`, `src/vs/platform/agentHost/node/agentHostPowerSaveBlocker.ts@5b559f5:113-119`). Its licence is MIT. The logic is small, so a port is low risk; a port keeps the MIT notice. Not verified: whether `systemd-inhibit --what=idle` (VS Code) or `--what=sleep` (AWK-002, which also blocks a sleep that the person starts) gives AWK-009 on each Linux desktop, and whether a daemon that runs as a system service can take the lock with no polkit rule. Not verified (2026-11-28): the runner does not read the event `background_tasks_changed` of Claude Code, which lists only background tasks, so a thread whose turn ended while a background task runs may read as Idle and release the hold after 2 minutes.

## 4. Security

The hub can open a session to every device. Thus the hub is a high-value target. Obey all the requirements in this section.

- **SEC-001.** The hub must use TLS for all client connections.
- **SEC-002.** The hub must ask for authentication before it accepts an API request or a tunnel request. The push token is an exception (Section 6.4). (D-7, R-081, R-111)
- **SEC-003.** The hub must encrypt credentials before it writes them to the database.
- **SEC-004.** The hub must read the encryption key from a file or a Docker secret. Do not keep the key in the database.
- **SEC-005.** The hub must not send a stored password or private key to the client.
- **SEC-006.** For SSH, the hub must record the host key of the device at the first connection.
- **SEC-007.** If the host key changes, the hub must stop the connection and show a warning to the operator.
- **SEC-008.** The hub must not be available on the public internet. See Section 4.1. One exception (R-241, OD-OBS8 and OD-OBS10): the public path of the observability extensions, off by default, with only the routes of OBS-061 ([extensions-plan.md](../plans/extensions-plan.md) Section 4.17.6). Its requirements are not approved (task OB1), so the exception has no effect until they are approved and the security review OB17 passes. The API, the GraphQL, the tunnels and the sign-in never use the public path.
- **SEC-009.** The client must not write a credential or a token to a log file.
- **SEC-010.** The hub must bind the SNMP secrets of a check (the v2c community and the v3 passwords) to the device host for which the operator entered them. The hub stores this host inside the encrypted value. The host is the host text of the device, not an address that the name resolves to, and letter case does not count: a name whose address changes keeps its secrets. Before the hub sends an SNMP request, it must compare the bound host with the host that it sends to. If they are different, the hub must not send a request. It must remove the secrets, record a failed attempt (CHK-002) with a message that tells the operator to enter the secrets again, and write one Warning event. An update of the check keeps a secret that the operator leaves out only for the same host, version and user name; otherwise it asks for the secret. Secrets that the hub stored before this rule are bound to the host that their device had when migration 0324 ran. This is the SNMP form of the rule for HTTP check secrets, which the hub keeps only for the same URL origin. (security review, 2026-11-13)
- **SEC-011.** The hub must bind each stored device credential (the SSH password, private key and passphrase, the RDP password and the VNC password) to the device host for which the operator entered it. The hub stores this host inside the encrypted value. The host is the host text of the device, not an address that the name resolves to, and letter case does not count. Each part of the hub that opens a credential to send it must give the host that it connects to, and the hub must open the credential only if that host is the bound host. This applies to a session start, the SSH, RDP and VNC tunnels, the SSH connection test, files, Wake-on-LAN through a relay, checks and metrics over SSH. If the hosts are different, the hub must not send the credential, and the session or the operation must not start. `startSession` must return `CONFLICT` with a message that says that the address of the device changed and that the operator must enter the credential again, and the hub must write one Warning event. The hub keeps the credential: it opens again if the operator changes the host back, and a new entry binds it to the new host. This rule is added to the host-key and certificate pins (SEC-006, SEC-007). It does not replace them, because a login token can accept a new host key or certificate. Credentials that the hub stored before this rule are bound to the host that their device had when migration 0220 ran. (security review, 2026-11-13)
- **SEC-012.** Proposed; not approved (OD-44). The operator must be able to change the encryption key of SEC-004 with no down time. The hub reads a set of keys: the first key seals, and each key opens. Each sealed value keeps the identifier of its key. A command seals each value again with the first key, and then gives the count of values for each key identifier. A check fails when a value names a key that is not in the set. The command writes no key and no value to its output (LOG-007). Source: semaphoreui/semaphore@fd6562b `cli/cmd/vault_rekey.go:15-70` and `vault_check.go:19-40` (MIT, port). All-in-one sweep, idea 30. Today each sealed row has a `key_id` (`crates/hub/src/fleet/credentials/host.rs:57`, `crates/hub/src/engine/sealing_keys/`), and no command seals the rows again. The welcome step tells the operator to keep the key with the backups; a key that leaked needs a way out that does not ask for each credential again.

### 4.1 Network model

Each computer that runs an Anima client must be on the same network as the hub and the devices. Anima does not supply remote access from the public internet.

The devices are at more than one site. Example: office 1, home and office 2. A mesh VPN joins the sites into one private network. A computer on this VPN is "on the network".

- **NET-001.** The hub must have a list of permitted client networks in CIDR format. The default is the VPN address range and the subnets of the sites.
- **NET-002.** The hub must refuse each API request, tunnel request and login from an address that is not in a permitted network. The hub must write the refusal to the event log.
- **NET-003.** The hub must listen only on its VPN interface and its private network interfaces. Do not bind the hub to a public interface. Exception (R-241): when the operator sets the public path on (SEC-008), one second listener may bind one public port with TLS. It serves only the routes of OBS-061 and refuses each other request with 404 ([extensions-plan.md](../plans/extensions-plan.md) Section 4.17.6).
- **NET-004.** If the client cannot connect to the hub, the navigation bar must show "Not on the network" and the hub address. For a hub that Anima.ing hosts, it must show "Hosted by Anima.ing" in place of the address, because that address is a port of the computer or the phone and says nothing (R-224). For a hub that Anima.ing hosts, the message must tell the operator to check the network of the computer ("Check this computer's network"), or on a phone or a tablet the network of the device ("Check this device's network"), and must not name a VPN. For each other hub, the message must tell the operator to check the VPN client. Data on the screen must show its age. (R-222, R-461)
- **NET-005.** The client has no default hub address. It uses the address that the sign-in to Anima.ing gave, the address of an invite, or the address that the operator typed in the desktop client. mDNS does not cross sites, so use mDNS only as a fallback on the local network. (R-225)
- **NET-006.** A later version can let the hub find new devices on each site with mDNS and an ARP scan. The operator must accept each found device before Anima adds it.
- **NET-007.** Approved as changed (R-NEW-mdnshub, OD-83). Not built. It is built only when a hub listens on a private address of its local network, and no hub that Anima sets up does so today: the hosted hub is not on the network of the operator, the hub of Docker Compose listens in its container and is published only on its VPN address (`deploy/compose.yaml`), and the local hub of the one-click install listens on loopback and is reached through the link (`crates/anima-local-hub/src/main.rs`). Such a hub can announce itself with mDNS on its local network, as the fallback of NET-005 permits. The announcement is off by default; the operator turns it on. It holds a random identifier, the port, the version of the protocol and the fingerprint of the certificate of the hub. A reset of the hub makes a new identifier. The hub gives these facts in a new read with no sign-in, which needs a ruling on the change of the contract (CON-001) and an exception to SEC-002. The name of the service instance is fixed text and the random identifier. The service record names the mDNS name of the host, and the announcement gives only the address on which the hub listens, not each address of the host. The announcement holds no user name and no OS version; the host name is visible, because each service record names a host. On Anima OS the announcement goes through the responder of the system (a service file of Avahi), not a second responder in the hub, and names the `.local` name of AOS-025 of [spare-computer-os.md](../proposals/spare-computer-os.md). A client on the same network can show "Found on this network" on the page behind "Join a hub" (HMD-022 of [hosted-mode.md](../proposals/hosted-mode.md)), with a change of its mockup (PLN-019). The announcement is not trusted, because each computer on the network can announce a hub. The client connects with the name in the certificate of the hub (DNS-002) and checks the fingerprint, and it opens the sign-in form only for a found hub that passed this check. The sign-in or the invite stays the step of trust. mDNS does not cross sites (NET-005), so NET-007 does not find a hub at a different site or a hub that Anima.ing hosts. On iOS, the phone application needs the keys `NSBonjourServices`, with the type of the service, and `NSLocalNetworkUsageDescription`, and it starts to browse only after a tap, so that the prompt of the system does not come at the first run. Source: sheprd-labs/sheprd@405c682 `crates/sheprd-remote-control/src/server/bonjour.rs:13-34,62-115` and `ios/SheprdRemote/Nearby/NearbyBrowser.swift:16-42` (Apache-2.0, port; not its use of the computer name as the host name, and not its announcement of each address); amantus-ai/vibetunnel@f78324f `ios/VibeTunnel/Services/BonjourDiscoveryService.swift:65-123` (MIT, copy); getumbrel/umbrel@1cd9cd68c `packages/umbreld/source/modules/system-ng/advertisement.ts:15-27` and `clients/apple/UmbrelKit/Sources/UmbrelKit/Discovery.swift:10-64` (the check of identity; PolyForm Noncommercial: idea only). From the all-in-one sweep of 2026-11-28 (the note "Ideas from All-in-One" of the business vault, idea umbrel-14). Today no code of the hub or the client uses mDNS; the hub gives only `/health` ("ok") before a sign-in (`crates/hub/src/routing/graphql.rs`); the client takes the address of the sign-in, of an invite or that the operator typed (`apps/client/src/lib/hub/`, `apps/client/src/lib/desktop/address.ts`).

### 4.2 Sites and VPN

```text
                  Hostinger VPS
        +----------------------------------+
        | Headscale (VPN coordination)     |
        | DERP relay (only when necessary) |
        | Anima hub, gateway, PostgreSQL   |  <- on the VPN address only
        +----------------+-----------------+
                         | encrypted, mostly direct between sites
      +------------------+------------------+
  Office 1             Home               Office 2
  Mac (client)         Linux PC           Linux PC
                       (subnet router)    (subnet router)
                       Pi-hole            Mac (client)
```

How it operates:

1. Each machine on the VPN gets a key and a VPN address from Headscale.
2. Headscale tells each machine where the other machines are. It does not carry their traffic.
3. The machines connect directly to each other with WireGuard encryption. If a firewall blocks a direct connection, traffic goes through the DERP relay on the VPS. The relay cannot read the traffic.
4. Anima does not know that the VPN exists. The operating system sends traffic for VPN addresses and site subnets through the VPN. All other traffic uses the normal internet connection.

| Item | Decision |
| --- | --- |
| VPN | Tailscale clients with a self-hosted Headscale control server |
| Control server location | Hostinger VPS |
| Site access | One subnet router at each site that has devices. The router advertises the site subnet. |
| Clients | Each Mac or PC that runs Anima runs the Tailscale client. The client starts at login and stays connected. |
| Appliances | Devices such as the Pi-hole do not need VPN software. They are available through the subnet router. |
| Exit node | Not used. The VPN carries only traffic for VPN addresses and site subnets (split tunnel). |

- **VPN-001.** Each site must use a different subnet, for example home `10.10.0.0/24`, office 1 `10.20.0.0/24`, office 2 `10.30.0.0/24`. Overlapping subnets cause route conflicts.
- **VPN-002.** Each device in Anima must record its site. The device list must have a site filter.
- **VPN-003.** Node keys of subnet routers, of the hub and of daemon-only devices (`tag:daemon`, which reach only the hub on TCP 443) must not expire. Node keys of client computers must expire after 180 days.
- **VPN-004.** The VPN access rules (ACLs) must permit only these connections:
  - Anima client computers to the hub, and to all devices.
  - The hub to all devices, for checks, metrics and sessions.
  - Subnet routers to their own site subnet.
  - Devices and appliances cannot start a connection to client computers.
- **VPN-005.** The hub must show for each site if the path is direct or relayed. A relayed path uses the bandwidth of the VPS.
- **VPN-006.** Wake-on-LAN does not cross sites. A later site daemon must send the Wake-on-LAN packet inside the site of the device (RA-031).
- **VPN-007.** The operator can use a different VPN at the same time. A full-tunnel VPN (for example a company VPN) can block the Anima VPN. The setup guide must tell the operator about this.
- **VPN-008.** The hub must read the status of its own VPN node through the LocalAPI proxy each 60 seconds. The hub must not log or store the raw status (LOG-007). Before the hub uses `DNSName`, `HostName` or `OS`, it must limit the length (63, 63 and 32 characters) and permit only printable characters.
- **VPN-009.** For each site, the hub must show the subnet router that serves the site subnet, if it is online, and the path. A router serves a site when its `PrimaryRoutes` holds the site subnet exactly. The path is:
  - direct, when the router is active and `CurAddr` is set;
  - peer relay, when `PeerRelay` is set;
  - relayed through DERP, with the region, when the router is active and `CurAddr` is empty;
  - not known, when there is no recent traffic.

  A node keeps its last known path (it is not "not known") for 3 reads after traffic stops. A Tailscale ping check (CHK-009) on the router keeps traffic flowing, so the path stays known. When a site has no such check, the client must suggest one. This makes VPN-005 exact.
- **VPN-010.** For each VPN node that the hub sees, the hub must show the key expiry. A node with a tag must show "never". If a tagged node has an expiry, the hub must write a warning event. For a client key, the hub must write one event at 30, 14, 7 and 1 days before expiry. The hub must write each of these events once, also after a restart.
- **VPN-011.** A peer of the hub that is not the hub, not a site router and not a device in Anima is "not in Anima". The hub must match a node to a device by its VPN address or its `DNSName`, never by `HostName`, because the peer chooses its `HostName`. A node with a tag has the role that its first matching tag gives: `tag:hub`, `tag:router`, `tag:daemon`. A router with no approved route for a site is a router that is "not in Anima". The hub must show each node that is not in Anima and write one event for it. This covers only nodes that the policy makes peers of the hub. The inventory check (VPN-013) finds the other nodes.
- **VPN-012.** The policy tests must check the full reachability table, not only pairs. For each pair of identity classes (client, hub, router of site X, device at site X, a device `/32`) and each protocol, the table must agree with the four rules of VPN-004.
- **VPN-013.** A script must compare a live node list with the expected inventory, and run the policy tests against the live nodes. It must report: a node of a user other than `operator`, a tag that is not in `tagOwners`, a tagged node with an expiry, a client key that expires after more than 180 days, a router with an advertised route that is not approved, and a node that is not in the expected list. The operator runs it after each enrolment, renewal and upgrade (`docs/procedures/setup/vpn.md`).
- **VPN-014.** At each Headscale upgrade, a harness must start the pinned Headscale image with the repository configuration and policy, and check: `headscale policy check` accepts the policy, and the node and route output of the pinned version parses with the inventory script.

VPS security:

- **VPS-001.** SSH to the VPS must use keys only. Disable password login and root login. SSH reaches the VPS only through the VPN interface, and from the hub container (VP-13): the hub may open SSH to the VPS's VPN address, so the VPS can be a device in Anima. sshd admits the admin user and one unprivileged user, `anima-probe`, which may log in only from the hub container's fixed address.
- **VPS-002.** The VPS firewall must permit only 443/tcp (Headscale and DERP), 3478/udp (STUN) and 41641/udp (WireGuard). All other ports are closed to the internet.
- **VPS-003.** The Headscale administration must be available only on the VPN.
- **VPS-004.** The VPS must install security updates automatically.
- **VPS-005.** The operator must confirm each change to the VPS or the Hostinger account. Automation must not change the VPS without this confirmation. A change that the operator starts in the app through a broker verb needs no confirmation in chat; the broker log replaces the `operator-changes.md` row for it (VP-4). A policy change still needs confirmation in chat.
- **VPS-006.** Back up the Headscale database and the Anima database each day to a site that is not the VPS.

#### 4.2.1 Domain names

The operator owns the domain `anima.ing`. Cloudflare holds its DNS.

| Name | Public DNS record | Points to | Purpose |
| --- | --- | --- | --- |
| `hs.anima.ing` | A, not proxied | VPS public IP | Headscale control server and DERP relay (Headscale `server_url`) |
| `hub.anima.ing` | A, not proxied | Hub VPN address (`100.64.0.0/10`) | Hub address for clients. The name is public, but only VPN members can connect. |
| `releases.anima.ing` | R2 custom domain (proxied) | Bucket `anima-releases` | Update feeds and downloads (Sections 3.9 and 3.10) |
| `<device>.net.anima.ing` | None | Headscale DNS only | VPN names of hosts (Headscale `dns.base_domain` = `net.anima.ing`) |

- **DNS-001.** The client must not use a default hub address (NET-005). With no saved address it shows the first-run choices. (R-225)
- **DNS-002.** The hub must use a Let's Encrypt certificate for `hub.anima.ing`. Get it with the DNS-01 challenge through the Cloudflare API, because the hub has no public port. Renew it automatically. This satisfies SEC-001 with a certificate that the client trusts without a pinned exception.
- **DNS-003.** The Cloudflare API token for DNS-01 must have only the permission "Zone DNS Edit" for `anima.ing`. Keep it in a Docker secret (SEC-004 rules apply). Do not log it.
- **DNS-004.** The `hs.anima.ing` and `hub.anima.ing` records must not be proxied. Cloudflare cannot proxy WireGuard, STUN or a VPN address.
- **DNS-005.** `hub.anima.ing` points to a private address. A connection from outside the VPN must fail. This keeps SEC-008: the public record shows the name and a VPN address only. The public path of R-241 (SEC-008) uses its own name with a public address; `hub.anima.ing` stays private, and no public record names the hub. The host firewall drops every packet for the VPS's own VPN addresses that does not arrive on the VPN interface or loopback, with one exception (VP-13): the hub container's fixed address on a Docker bridge may reach the VPS's VPN address on 22/tcp and ICMP echo (rate-limited), and no other port.
- **DNS-006.** Headscale `dns.base_domain` must be `net.anima.ing`. It must not be `anima.ing`, because Headscale does not permit a base domain that contains the `server_url` host. Device names under `net.anima.ing` do not have public records.
- **DNS-007.** `releases.anima.ing` must be the custom domain of the R2 bucket `anima-releases`. `updates.anima.ing` and its redirect rule are removed (changed by R-107).
- **DNS-008.** The operator must confirm each change to the Cloudflare account or the `anima.ing` zone, as for the VPS (VPS-005).

### 4.3 Traffic data (later)

The VPN encrypts traffic between machines, and most traffic does not go through the VPS. Thus the VPN does not give a central record of traffic. These two sources give traffic data:

| Source | Data | Method |
| --- | --- | --- |
| Pi-hole | DNS queries: time, device, domain, result | Pi-hole API, read by the hub |
| Subnet routers | Flow records: time, source, destination, port, protocol, bytes | `conntrack` or nftables flow logs, sent to the hub |

- **TRF-001.** Anima must collect metadata only. Anima must not record the content of traffic.
- **TRF-002.** Traffic data is sensitive. The client must show it only to the operator. Do not send it to a service outside the network.
- **TRF-003.** At a shared site (for example an office), traffic data can include the activity of other people. The operator must set traffic data on for each site, and must have permission to record it.
- **TRF-004.** The hub must keep raw traffic data for 30 days and summaries for 1 year. A later "memory" function can use these summaries.

## 5. User interface

### 5.1 Colour scheme

Colour is themeable (UR-2, 2026-11-11). Colours are kept at two levels: **palettes** (raw colours, one
file per scheme) and **semantic roles** (what a colour means in the interface). A role maps to a
value of the active palette for each appearance, dark and light. Two palettes ship: **Graphite**
(the default: neutral greys with nord8 as its one accent and the Nord aurora colours for status) and
**Nord** (operator decision, 2026-11-12). The default appearance is dark.

#### 5.1.1 Palettes

**Graphite** has its own neutral greys for surfaces, borders and text (values in `design/tokens/palettes/`), takes nord8 as its accent in dark and a deep nord8 in light, and takes its status colours from the Nord aurora values below, lifted or deepened by the UI-005 rule.

**Nord:**

| Primitive | Value | Primitive | Value |
| --- | --- | --- | --- |
| nord0 | `#2E3440` | nord8 | `#88C0D0` |
| nord1 | `#3B4252` | nord9 | `#81A1C1` |
| nord2 | `#434C5E` | nord10 | `#5E81AC` |
| nord3 | `#4C566A` | nord11 | `#BF616A` |
| nord4 | `#D8DEE9` | nord12 | `#D08770` |
| nord5 | `#E5E9F0` | nord13 | `#EBCB8B` |
| nord6 | `#ECEFF4` | nord14 | `#A3BE8C` |
| nord7 | `#8FBCBB` | nord15 | `#B48EAD` |

The palette also holds derived values: a surface tier below nord0 for dark, a raised tier above
nord6 for light, the lifted status colours for dark, the deep status colours for light
(`nord-11-deep` to `nord-15-deep`, WP-50) and a deep nord10 as the light accent. Each derived value
records the colour it comes from and the rule that made it.

#### 5.1.2 Semantic roles

| Role | Use |
| --- | --- |
| `surface-sunken` | Page background behind cards in a grid, the logs panel body, inputs on a raised card |
| `surface-base` | Window background, navigation bar |
| `surface-raised` | Cards, tables, form sections, menus |
| `surface-overlay` | Dialogs, popovers, HelpTips |
| `surface-hover`, `surface-selected` | Row and item states |
| `border-subtle` | Where two equal surfaces meet; table row separators |
| `border-strong` | Inputs and other control edges, at least 3:1 on `surface-raised` and `surface-sunken` (WCAG 1.4.11); every border under `prefers-contrast: more` |
| `text`, `text-secondary`, `text-tertiary`, `text-quiet` | Primary text; secondary text; placeholder and disabled text (never the only carrier of information); quiet text for the second line of a row and for a count beside a label, at least 4.5:1 on `surface-base` |
| `planned` | Things that are configured but not yet running: a planned machine, a pending change |
| `accent`, `accent-hover`, `accent-pressed`, `on-accent`, `accent-tint` | The one accent: active place, focus, the primary action |
| `status-up`, `status-down`, `status-degraded`, `status-warning`, `status-maintenance`, `status-unknown` | Status shapes: dots, edges, bars |
| `status-*-text`, `status-*-tint` | Status badge text and badge fill |
| `danger`, `on-danger` | Destructive buttons; `on-danger` reaches 4.5:1 on `danger` in every palette and appearance |
| `scrim`, `focus-ring` | Modal dim; the 2 px focus outline |
| `chart-*` | Chart grid, axis, threshold and series colours |

- **UI-001.** All colours in the user interface must come from semantic roles. A role maps to a value of the active palette, for each appearance. Component code must never name a palette value. (UR-2)
- **UI-002.** Secondary text must reach 4.5:1 on every surface tier it is used on, in every palette and appearance. (The old Nord rule, "do not use nord3 for text on nord0 or nord1", is a case of this rule and is checked by its test.)
- **UI-003.** A status must not use colour as the only indicator. Show a text label or an icon with the colour.
- **UI-004.** Text on an accent fill must use the `on-accent` role, which must reach 4.5:1 on `accent`.
- **UI-005.** Every palette must fill every role, in dark and in light. A status colour used as text must reach 4.5:1 on the surface it sits on; used as a shape (dot, edge, bar), 3:1. Where a palette's raw colour misses, the palette derives a value by mixing toward its darkest base (light appearance) or its lightest base (dark appearance) until it passes, as WP-50 did for nord11 to nord15. The light accent of Nord is a derived deep nord10, not nord3; the light accent of Graphite is a derived deep nord8. The operator must be able to choose Dark, Light or System. The client must save the choice on the device. (D-27, R-081, R-086, UR-2)
- **UI-023.** Palettes are registered in one theme registry (`design/tokens/palettes/`). Each entry has a name, a licence line and values for both appearances. Graphite is the default; Nord is the second palette. Adding a palette must need no component change (TOK-011).
- **UI-032.** The Appearance section has a "Colours" choice of the registered palettes (Graphite or Nord). It is saved on the device, applies at once and before the first render after a restart, and no component reads it: it selects the role values only.
- **UI-024.** A design test must fail if a registered palette leaves a role empty for an appearance, or misses a contrast rule of UI-002, UI-004 or UI-005.

### 5.2 Typography and spacing

Anima uses a proportional sans, IBM Plex Sans, for interface text and IBM Plex Mono for machine text, with Carbon and Simple Icons for icons (UR-3, 2026-11-11; UR-7, 2026-11-13: the website's design language, so Plex Mono replaces Fira Code). The operator can change the interface text and the monospace text to OpenDyslexic in Settings, each on its own (UI-020). OpenDyslexic comes from the Nerd Fonts project, patched with its icons; the interface no longer draws icons from a font (UI-014).

| Use | Font family | File | Licence |
| --- | --- | --- | --- |
| Interface text (default) | IBM Plex Sans | ExtraLight (200), Regular (400) and Medium (500) from the `IBM/plex` release, shipped unchanged because the licence reserves the name "Plex"; the release and hashes are pinned in `fonts.lock.json` | SIL OFL 1.1 |
| Machine text: IP addresses, host names, ports, keys, fingerprints, commands, log messages, code (default) | IBM Plex Mono | Regular (400) and Medium (500) from the `IBM/plex` release, pinned in `fonts.lock.json` | SIL OFL 1.1 |
| Interface text (choice) | OpenDyslexic Nerd Font Propo | `ryanoasis/nerd-fonts`, `patched-fonts/OpenDyslexic/Regular/OpenDyslexicNerdFontPropo-{Regular,Bold,Italic,BoldItalic}.otf` | SIL OFL 1.1 |
| Terminal; IP addresses, host names, code (choice) | OpenDyslexicM Nerd Font Mono | `ryanoasis/nerd-fonts`, `patched-fonts/OpenDyslexic/Mono-Regular/OpenDyslexicMNerdFontMono-Regular.otf` | SIL OFL 1.1 |
| Symbols in machine text (fallback) | Symbols Nerd Font | `patched-fonts/NerdFontsSymbolsOnly/SymbolsNerdFont-Regular.ttf` | MIT |

- **UI-010.** Use IBM Plex Sans for all interface text by default. OpenDyslexic Nerd Font Propo is the alternative (UI-020).
- **UI-011.** Use the monospace font only for machine text: IP addresses, host names, ports, keys, fingerprints, commands, log messages and code. IBM Plex Mono is the default, with the bundled Symbols Nerd Font as its fallback for icon glyphs in remote output; OpenDyslexicM Nerd Font Mono is the alternative (UI-020). Turn ligatures off for machine text (`font-variant-ligatures: none`). The SSH terminal uses OpenDyslexicM Nerd Font Mono (RA-011). Use the "Mono" variant in the terminal, because its icons are one cell wide.
- **UI-014.** Interface icons are Carbon icons (IBM, Apache-2.0); operating-system and brand marks are Simple Icons (CC0-1.0) (UR-7). Each is drawn as inline SVG in the text colour. Do not use image files, icon fonts or a third icon library. This also holds for the marks of the programs in Code (Claude, OpenAI) and for the marks of operating systems in the Devices list (Pop!_OS, Anima OS): no brand colour (R-396, R-395).
- **UI-015.** Each icon must have `aria-hidden="true"`. A button that has only an icon must have a text label for screen readers and a tooltip.
- **UI-016.** Refer to each icon by its Iconify id in the code, for example `carbon:chip` or `simple-icons:ubuntu`. `design/bin/icons.ts` copies the shapes of every named icon from the pinned `@iconify-json/carbon` and `@iconify-json/simple-icons` packages into one generated file, `$lib/icons/shapes.ts`, so the package holds only icons in use. Do not write SVG markup for an icon in a component.
- **UI-017.** The client must include the font files in the application package. Do not load fonts from the internet at run time.
- **UI-022.** The Bold and Italic files of OpenDyslexic Nerd Font Propo are not in the Nerd Fonts v3.4.0 release. They are on the main branch. Pin the font files to commit `f034eeafc0ccf79afa8dd952feb86b18e5d0469e` until a release includes them.
- **UI-018.** Each font licence file must be in the application package and in the "About" information.
- **UI-019.** Use `text-md` (0.875 rem) for body text, `text-sm` (0.8125 rem) for dense tables and for labels (never smaller), `text-xs` (0.75 rem) only for badges and chart axes, and `leading-normal` (1.5). A section title must be visibly larger and bolder than body text. Use weights 400 and 500 only, and 200 for the one display title of a page (`text-display`, UR-7). Hierarchy must hold by size, colour and space as well as weight, because OpenDyslexic has only 400 and 700 and shows 500 as 400. OpenDyslexic is wider and taller than most fonts: test each layout in both interface typefaces. See Section 5.5.
- **UI-021.** Apple recommends the system font first. Anima bundles IBM Plex Sans and offers OpenDyslexic for readability. This is a deliberate exception. The system font stays the fallback in every font token.
- **UI-020.** The Settings page has two choices, "Interface font" and "Monospace font". "Interface font" is IBM Plex Sans (the default) or OpenDyslexic; "Monospace font" is IBM Plex Mono (the default) or OpenDyslexic. A saved monospace choice of "Fira Code" from an earlier version becomes the new default. Each is saved on the device. A saved interface-font choice of "Fira Code" from an earlier version becomes the new default. The choice changes the `font-ui` and `font-mono` tokens, so no component reads it. A choice applies at once and before the first render after a restart. Icons do not change. More typefaces or text roles can be added to the same choice later.
- **UI-012.** Use a 4-pixel spacing grid. Use the `space-*` tokens (Section 5.5.3).
- **UI-013.** Interactive controls must have a minimum target size of 24 by 24 pixels on desktop and 44 by 44 points on iOS. Control heights come from the `control-*` tokens: `control-md` 32 px (the default), `control-sm` 28 px (dense rows and table actions only), `control-lg` 40 px (sign-in, empty-state actions). Text fields, selects, buttons and segmented controls in one row share one height.
- **UI-025.** Numbers that are compared in columns or that update (uptime, metrics, counts, times in tables) must use tabular figures (`font-variant-numeric: tabular-nums`).
- **UI-026.** An icon always stands beside a word and never in place of it, except an icon-only button in a dense row (UI-015). Icons lead navigation items; status, beside the word; the leading slot of a button that opens something (Connect, Add device); section heads, key-value labels and detail lists (UR-7); and the device-type and operating-system marks. Form labels and chips have no icon. Icons are `icon-sm` (16 px) beside body text and `icon-md` (18 px) in navigation, in the text colour of their context; only status icons take a status colour.
- **UI-027.** Truncation and spacing. A name may be cut only with an ellipsis and a full-text tooltip; badges and buttons must never shrink a name below 12 characters. Machine text never truncates in the middle of a value: it wraps, or is shortened with a copy button and the full value in a HelpTip. Inside a component, spacing uses only `space-1`, `space-2` and `space-3`; between components, `space-4` and `space-6`. Related things are closer than unrelated things. A box is sized by its content: no card has a fixed height, and an empty card shows an empty state sized to its message.
- **UI-028.** HelpTip. Defaults, explanations, allowed ranges and fingerprints go in a HelpTip (an "i" control). It opens on click or focus, stays while the pointer is over it, and closes with Escape (WCAG 1.4.13). It must never be placed over a live remote display (MAT-008). A constraint the operator needs to fill a field correctly stays visible. An error is never in a HelpTip.
- **UI-029.** Button tones are primary (accent fill), secondary (neutral fill), ghost (text only) and danger. A view has at most one primary button. A destructive action never sits inside the form it affects; it goes into a separate group at the end of the page.
- **UI-030.** Every page and panel that loads data must have an empty, a loading and an error state. An error state names what failed in plain words, gives the next step (for example "Retry" or "Open Hub settings") and puts the technical cause in a HelpTip. It replaces the content that failed to load and nothing else.
- **UI-031.** A percentage has no space before "%". Uptime shows one decimal ("99.9%"), and "100%" when every check in the period was up. Metric values show whole percents.

### 5.3 Navigation bar

The navigation bar is on the left side of the window on desktop and web. It is at the bottom of the screen on iOS and on Android.

| Position | Item | Icon | Page |
| --- | --- | --- | --- |
| Top | Devices | Server | Devices page (Section 6) |
| Top | Live sessions | Monitor with play | Live sessions page (NAV-008) |
| Bottom | Settings | Gear | Settings page (Section 7) |

The logo block at the top of the navigation bar is 24 px high (UR-6).

- **NAV-001.** The navigation bar must show the page items at the top: Devices first. Hosting must be directly below Code and above Agent usage; where Code is not shown (a browser), Hosting must be directly below Devices (HSE-001 of [hosting-section.md](../proposals/hosting-section.md), R-427). Live sessions must be at the foot of the bar, below a divider and directly above the status of the hub. Extensions and then Settings must be the last items, below the status of the hub; the phone bar has no Extensions item (MOB-010) and reaches that page from Settings. Every item must open a page or a panel. Each label must fit on one line in both interface typefaces (R-255).
- **NAV-002.** The navigation bar must show the active item with an `accent-tint` fill, the accent colour on its icon and a 3 px accent bar on its leading edge.
- **NAV-003.** The navigation bar must show the connection status of the hub immediately above the Extensions and Settings items as a status icon, with an accessible name (for example "Hub connected: hub.anima.ing") and a HelpTip with the hub name, the state and the time of the last answer. When the hub is disconnected the page also shows a banner.
- **NAV-004.** The Devices page must be the start page.
- **NAV-005.** The operator must be able to go to each page with the keyboard.
- **NAV-006.** The operator must be able to collapse the navigation bar to icons and expand it again with a control at the trailing end of the logo row. The app must keep the choice on the device.
- **NAV-007.** On macOS the window must draw under the title bar. The window buttons must sit in the top row of the navigation bar, and that row and the strip above the page must move the window.
- **NAV-008.** The Live sessions page must list every live session with its device, protocol, start time and duration, with "Show" and "End session" for each (RA-034). With no live session it shows an empty state that points to the Devices page.
- **NAV-009.** Before sign-in the window must show only the sign-in page: no navigation items and no hub status. The sign-in form is centred, with the logo above it and a primary "Sign in" button. In the desktop app the hub address is one line under the form (the hub's host name with a "Change" ghost button); "Change" opens the address field in place, and the address is saved when the operator signs in or presses Enter in it, so the page has one primary button. In a browser the same line names the hub that served the page, with no "Change" (CLI-002, UR-7 D13). Sign-in has two steps (operator decision, 2026-11-12). Step 1 asks for the user name and password and sends nothing. Step 2 asks for the authenticator code in six single-digit boxes, centred: typing moves to the next box, Backspace to the previous one, a pasted six-digit code fills all six, and the sixth digit submits; it has a "Back" link to step 1 and a "Sign in without a code" link for an account with no second factor (OD-2). The hub then checks all three together and keeps its single answer for every failure (SEC-002): a refusal returns to step 1 with the message, keeping the user name.
- **NAV-010.** Every page must have a visible title (`h1`) and must set the window and document title to "<page> – Anima.ing".
- **NAV-011.** The operator must be able to open a command palette with ⌘K on macOS, and with Ctrl+K on Linux and the web. It finds devices by name, host and IP address, the pages, and the Settings sections. For a found device it offers "Connect" with each protocol that is set up, "Wake" and "Open". The palette works with the keyboard only and is an ARIA combobox with a list box. In a session tab, the shortcut goes to the remote device, not to the palette. (R-115)

### 5.4 Design principles

Anima uses the eight design principles from Apple (*Principles of Great Design*) and the fluid interface rules from *Designing Fluid Interfaces* (WWDC 2018). This table shows what each principle means for Anima.

| Principle | Meaning for Anima |
| --- | --- |
| Purpose | Each screen helps the operator find a problem or get into a device. Do not add a function that does neither. |
| Agency | The operator stays in control. Give undo for small actions. Ask for confirmation only for actions that are destructive and cannot be undone, for example delete or stop. |
| Responsibility | Never show a credential. Show the TLS and host key status before the operator trusts a device. |
| Familiarity | Things that look the same must operate the same. A session tab always operates the same, for SSH, RDP, VNC or Web. |
| Flexibility | Desktop has precise pointer control and dense layouts. iOS has touch and short tasks. Adapt the layout to the platform. |
| Simplicity | Show the common path first: status and "Connect". Put advanced settings one level deeper. |
| Craft | Each value for colour, space, time and motion comes from a token (Section 5.5). Do not use a value that you cannot explain. |
| Delight | The result of the other seven principles. Anima must feel calm and confident. Do not add decoration. |

Feedback has four types: status, completion, warning and error. Each screen must answer these questions: Where am I? Where can I go? How do I go back?

- **UI-033.** Proposed; not approved (OD-45). Each action has one confirmation tier, from the question "can it be undone?": no confirmation for an action that can be undone, one confirmation for a stop, and the typed name of the target for a loss of data. The hub keeps the tier of each mutation where it registers the mutation, so that the client, an API key and an MCP tool get the same rule. For an MCP tool the typed name is the `confirm` argument of MCP-007; CMD-024 stays. Source: Higangssh/homebutler@9472276 `internal/server/tier.go:43-61`, `internal/server/server.go:208-250,286` and `web/src/lib/ConfirmByName.svelte:9-47` (MIT, copy). All-in-one sweep, idea 21. Today the client has one plain confirmation, and MCP-025 can put a question before each destructive MCP tool.
- **UI-034.** Proposed; not approved (OD-46). Translation, in two steps. Step 1: each visible text of the client comes from a catalogue with English as the source, and a test fails on a visible text that is not in the catalogue. The hub sends an error as a key with values, not as a sentence. Step 2, with its own ruling: a workflow translates only the English texts that changed, against a copy of the last translated English, and opens a branch for review. Source: the process of getumbrel/umbrel@1cd9cd6 `.github/workflows/update-translations.yml` (PolyForm Noncommercial: idea only); the test for text outside the catalogue from OpenRMM (AGPL-3.0-only: idea). All-in-one sweep, idea 40 (effort L). Twelve of the twenty tools ship translations. Today the client has no catalogue: a search for `i18n`, `translat` and `locale` finds only `toLocaleString`. The writing rules of Section 0 apply to the English source.
- **UI-035.** Proposed; not approved (OD-45). The operator can export each table of the client (devices, checks, logs, metrics) as CSV. The export must put `'` before each cell that starts with `=`, `+`, `-`, `@`, a tab or a carriage return, also after spaces or invisible characters at the start, and also for the full-width forms of these signs, so that a spreadsheet does not run the cell as a formula. The command line needs no CSV: it has JSON (CMD-030 reason). Source: openrmm-project/openrmm@daf2740 `openrmm/src/ui.jsx:596-625` and `tests/csv-security.test.mjs:13-47` (AGPL-3.0-only: a ported file stays version 3 only, so write the cases again from this text). All-in-one sweep, idea 39. Device names and check messages come from the machines. Today the client has no CSV export.

### 5.5 Design tokens

A design token is a named design value, for example a colour, a space or a spring. All interface code must use tokens. This makes the design consistent and lets one change update all platforms.

#### 5.5.1 Source and outputs

| Item | Decision |
| --- | --- |
| Format | W3C Design Tokens Community Group format (`.tokens.json`) |
| Location | `design/tokens/` in the repository |
| Build tool | Style Dictionary (version 4 or later) |
| Output: interface | `apps/client/src/styles/tokens.css` (CSS custom properties on `:root`) |
| Output: animation code | `apps/client/src/lib/motion/tokens.ts` (typed constants for springs and thresholds) |
| Output: hub | `crates/theme` (the Nord colour table, and the gateway's terminal colour scheme for the Guacamole tunnel; the SSH terminal's theme comes from `tokens.css`, RA-010) |
| Output: documentation | A generated token page in the design documentation |

- **TOK-001.** The token files are the single source of truth. Do not edit the generated files.
- **TOK-002.** The build must make all outputs from the token files. The gate script (CQ-010) must fail if a generated file is not current.
- **TOK-003.** A CSS gate (Stylelint) must refuse raw values in component code. This applies to colours, durations, easing curves, z-index values and font families. Existing exceptions go in a baseline that can only become smaller.
- **TOK-004.** A token can change its value. A token must not change its meaning. To change a meaning, add a new token and remove the old token.

#### 5.5.2 Token levels

| Level | Purpose | Example name | Example value |
| --- | --- | --- | --- |
| Primitive | A raw value with no meaning | `--nord-8` | `#88C0D0` |
| Semantic | A value with a meaning in the interface | `--accent` | `var(--nord-8)` |
| Component | A value for one component | `--btn-primary-bg` | `var(--accent)` |

- **TOK-010.** Component code must use semantic tokens or component tokens. Component code must not use primitive tokens.
- **TOK-011.** A theme is a palette and an appearance (dark, light, high contrast). Changing either changes only semantic role values. The light theme (UI-005), a high-contrast theme and a new palette must not need changes to components.

#### 5.5.3 Token groups

| Group | Tokens | Values |
| --- | --- | --- |
| Colour, palette | `nord-0` to `nord-15` and the derived Nord values; one group per registered palette (UI-023) | Section 5.1.1 |
| Colour, semantic | The roles of Section 5.1.2 | Section 5.1.2 |
| Colour, tint | `accent-tint`, `status-*-tint` | The colour at 12 to 16 % on its surface, set per palette so that `status-*-text` keeps 4.5:1 on it |
| Font family | `font-ui`, `font-mono`, `font-ui-opendyslexic`, `font-mono-opendyslexic`, `font-icon` | Section 5.2 |
| Font size | `text-xs`, `text-sm`, `text-md`, `text-lg`, `text-xl`, `text-2xl`, `text-display` | 0.75, 0.8125, 0.875, 1, 1.25, 1.5, 2.25 rem |
| Line height | `leading-tight`, `leading-normal`, `leading-relaxed` | 1.2, 1.5, 1.7 |
| Tracking | `tracking-tight`, `tracking-display`, `tracking-body`, `tracking-small`, `tracking-label` | −0.03 em (the display title), −0.01 em, 0, +0.01 em, +0.14 em (a one-time code; no label uses it: a label is in sentence case with `tracking-small`, R-279) |
| Weight | `weight-light`, `weight-regular`, `weight-medium` | 200, 400, 500 (UR-7; OpenDyslexic has 400 and 700 only, so it shows 200 and 500 as 400) |
| Space | `space-0` to `space-16` | 0, 0.25, 0.5, 0.75, 1, 1.25, 1.5, 2, 2.5, 3, 4 rem (4-pixel grid) |
| Radius | `radius-sm`, `radius-md`, `radius-lg`, `radius-pill` | 2, 4, 4, 999 px (UR-7: the website's near-square corners) |
| Border width | `border-thin`, `border-focus` | 1, 2 px |
| Icon size | `icon-sm`, `icon-md`, `icon-lg` | 16, 18, 20 px, as rem |
| Control height | `control-sm`, `control-md`, `control-lg` | 28, 32, 40 px, as rem |
| Content width | `content-form`, `content-page` | 44 rem, 90 rem |
| Target size | `target-min-desktop`, `target-min-touch` | 24 px, 44 pt |
| Elevation | `elevation-0` to `elevation-3` | Section 5.6 |
| Material | `material-chrome`, `material-panel`, `material-overlay` | Section 5.6 |
| Layer (z-index) | `layer-base`, `layer-sticky`, `layer-nav`, `layer-popover`, `layer-modal`, `layer-toast` | 0, 10, 20, 30, 40, 50 |
| Breakpoint | `bp-compact`, `bp-medium`, `bp-wide` | below 768 px, 768 to 1100 px, above 1100 px |
| Motion | `duration-*`, `ease-*`, `spring-*`, `stagger-*`, `threshold-*` | Section 5.7 |

- **TOK-020.** Font sizes and spaces must use `rem`, so that the layout grows with the text size setting of the operating system. This replaces the pixel values in UI-019.
- **TOK-021.** Tracking changes with the font size. Do not use one letter-spacing value for all sizes. OpenDyslexic letters have a heavy base and are wide. Thus use only a small negative tracking for large text.

### 5.6 Materials and depth

The navigation bar, the session toolbar and the logs panel header are floating layers. The content moves below them.

| Token | Use | Value | Reduced transparency |
| --- | --- | --- | --- |
| `material-chrome` | Navigation bar | `surface-base` at 76 % opacity, blur 28 px, saturation 160 % (operator instruction, 2026-11-13) | `surface-base`, no blur, no edge, no sheen |
| `material-panel` | Side panels | `surface-raised` at 82 % opacity, blur 16 px, saturation 130 % (operator instruction, 2026-11-13) | `surface-raised`, no blur, no edge, no sheen |
| `material-overlay` | Menus, popovers, tips, the modal's glass layer | `surface-overlay` at 86 % opacity, blur 32 px, saturation 150 % (operator instruction, 2026-11-13) | `surface-overlay`, no blur, no edge, no sheen |
| `material-edge` | The 1 px inner edge of every material | White at 14 % (dark) or 80 % (light) (operator instruction, 2026-11-13) | Transparent |
| `material-sheen` | The top-to-bottom sheen of every material | White at 5 % at the top edge, none at the bottom edge, in both appearances (operator instruction, 2026-11-13) | Transparent |
| `elevation-1` | Cards | Surface contrast only (`surface-raised` on `surface-sunken`): no border, no shadow | A `border-strong` outline under `prefers-contrast: more` |
| `elevation-2` | Popovers, menus | Shadow 0 4 px 16 px, the palette's shadow colour at 40 % | Same |
| `elevation-3` | Modal dialogs, sheets | Shadow 0 12 px 40 px, the palette's shadow colour at 55 % | Same |

- **MAT-001.** A larger surface must have a stronger blur and a deeper shadow than a small surface.
- **MAT-002.** Do not put a translucent surface on a different translucent surface.
- **MAT-003.** A modal task (for example the "Add device" form or a confirmation) must dim the content behind it with a scrim at 50 % (dark) or 35 % (light). A modal is centred, uses `surface-overlay` and `elevation-3`, and shows a fade at an edge where its content scrolls. A panel that does not stop the work (for example the logs panel) must not use a scrim.
- **MAT-009.** The logs panel is opaque `surface-raised` with an `elevation-2` shadow on its top edge; nothing shows through it. While it is open, the page gets bottom padding equal to the panel's height, so every card can be scrolled above it.
- **MAT-004.** Where content moves below floating chrome, use a short fade mask at the edge. Do not use a hard 1-pixel line.
- **MAT-005.** Text on a translucent material must use `text`, not `text-secondary`.
- **MAT-006.** The client must obey `prefers-reduced-transparency` and `prefers-contrast: more`. With `prefers-contrast: more`, materials are solid and borders use `border-strong`.
- **MAT-007.** WebKitGTK on Linux can be slow with `backdrop-filter`. Measure the frame time of the Devices page on the reference Linux computer. If it is more than 16.7 ms, the Linux build must use the "reduced transparency" values.
- **MAT-008.** Never animate the content of a remote display (SSH terminal, RDP, VNC or Web view). Do not put a material or a blur over a live remote display. Menus and dialogs that can lie over a live display stay solid.
- **MAT-010.** (operator instruction, 2026-11-13) A material shows a 1 px inner edge (`material-edge`, an inset shadow, so the layout does not move) and a sheen (`material-sheen`, a gradient of at most 6 %). One stylesheet, `styles/materials.css`, makes them; a component does not repeat the blur. Reduced transparency, `prefers-contrast: more` and `data-transparency="reduce"` (MAT-007) remove the blur, the edge and the sheen together. A material inside another material is solid (MAT-002). The opacities are the least that keep `text` at 4.5:1 over the worst backdrop in every palette (MAT-005); a test computes it. A modal puts its glass on a layer behind its content, because a backdrop filter makes its owner the containing block of a fixed HelpTip. While glass is on hold (UR-7, D15, 2026-11-13) the navigation bar is opaque `surface-sunken` with a `border-subtle` edge and does not take `material-chrome`.

### 5.7 Motion

#### 5.7.1 Rules

Motion in Anima tells the operator something. Examples: "this came from there", "this finished" and "this is the same item". If a motion does not tell the operator something, do not add it.

- **MOT-001. Response.** Show feedback on pointer-down, not on click. A control must change in less than 100 ms after input.
- **MOT-002. Interruption.** The operator must be able to interrupt each motion. Do not block input during a transition. A new motion must start from the current position on the screen, not from the end value of the old motion.
- **MOT-003. Springs.** Use springs for each motion that the operator can touch or interrupt. Use a duration and a curve only for opacity and colour changes.
- **MOT-004. No bounce without momentum.** Use critically damped springs (damping ratio 1.0) by default. Use a bounce (damping ratio 0.8) only after a drag or a flick.
- **MOT-005. Spatial consistency.** An item must leave on the same path that it came in on. A menu, popover or session tab must grow from the control that opened it (`transform-origin` at the control).
- **MOT-006. Performance.** Animate only `transform` and `opacity`. Do not animate `width`, `height`, `top` or `left`. Use the individual `translate`, `scale` and `rotate` properties, so that two motions on one item do not overwrite each other.
- **MOT-053. Resolve entrance.** (UR-7) A page's content resolves as it enters: each block of the page rises 4 px out of a 6 px blur, in order, on `duration-base` and `ease-enter`, staggered by `stagger-list`. It is the one exception to MOT-006: the blur is short and plays once. It plays on first load and on a route change, never when a list re-renders in place. Under reduced motion it is a fade with no rise and no blur. The detail bar's reason line (UR-7, D16) folds from its height to none as the bar pins, on `duration-base`; it is the only height that animates, and it is instant under reduced motion.
- **MOT-007. Layout shift.** Loading must not move content. A placeholder (skeleton) must have the same size as the content that replaces it. The cumulative layout shift of each page must be 0.
- **MOT-008. Readings.** A metric value (CPU, memory, VRAM, response time, uptime) must change with a cross-fade. It must not count up or down, because a count shows values that did not occur. A bar can move to its new length.
- **MOT-009. Honest progress.** A progress indicator must show the real progress. Do not use easing on progress. The one exception is the segments under the connection steps: the segment of a step that ended fills on a spring, and no segment fills before its step ended (R-463).
- **MOT-010. Do not animate.** Do not animate focus rings, terminal text, remote displays, error text, or values in the audit log. Do not use confetti, particles, glows or bounces as decoration. The one exception is the doors mark drawn in points behind the sign-in form (UR-7, D13): it drifts slowly, and with reduced motion it is drawn once and stays still (MOT-040).
- **MOT-011. Ambient motion.** The only motion that repeats is the "Live" indicator for GraphQL subscriptions, the terminal cursor and, in Code, two motions copied from T3 Code (operator, 2026-11-23, "A: copy T3"): the pulse of the status mark of a thread that works or sets up, and the shine across the line of a tool that runs. The connection steps add two more (R-463): the ring that goes out from the mark of the step that runs, and the arc that turns around that mark. Each one must stop when the window is not visible, with reduced motion (the Settings choice or the system, MOT-043) and, for the two Code motions and the two motions of the connection steps, when the work or the step stops. The two Code motions change only opacity or transform and keep T3's timing.

#### 5.7.2 Motion tokens

Springs use the two Apple parameters: damping ratio and response. The token build converts them to the values of the spring library with these formulas:

- stiffness = (2π ÷ response)²
- damping = 4π × damping ratio ÷ response
- mass = 1

| Token | Value | Use |
| --- | --- | --- |
| `spring-default` | damping 1.0, response 0.35 s | Most motion |
| `spring-snappy` | damping 1.0, response 0.25 s | Menus, popovers, tab selection indicator |
| `spring-move` | damping 1.0, response 0.4 s | Reorder, shared items (card to detail) |
| `spring-momentum` | damping 0.8, response 0.3 s | After a drag or a flick: session tabs, toasts, sheets, panel resize |
| `duration-instant` | 0 ms | State changes that must not move |
| `duration-press` | 100 ms | Press feedback |
| `duration-fast` | 150 ms | Exits, hover colour |
| `duration-base` | 200 ms | Cross-fades, theme change |
| `duration-highlight` | 1500 ms | Fade of the highlight on a new log row or a status change |
| `ease-enter` | `cubic-bezier(0.2, 0, 0, 1)` | Opacity and colour in |
| `ease-exit` | `cubic-bezier(1, 0, 0.8, 1)` | Opacity and colour out (mirror of `ease-enter`) |
| `stagger-list` | 20 ms, maximum 8 items | List items that come in together |
| `threshold-drag` | 10 px | Movement before a drag starts |
| `threshold-loading` | 300 ms | Wait before a skeleton or spinner shows |
| `threshold-loading-min` | 500 ms | Minimum display time of a spinner after it shows |
| `projection-deceleration` | 0.998 | Momentum projection (MOT-032) |
| `rubberband-constant` | 0.55 | Resistance at a limit (MOT-033) |

- **MOT-020.** The client must use the `motion` library (vanilla JavaScript API) for springs. It works with each user interface framework in OD-1.
- **MOT-021.** Thresholds are not motion. Reduced motion must not change `threshold-*` tokens.

#### 5.7.3 Motion roles

| Role | Where | Enter | Exit | Reduced motion |
| --- | --- | --- | --- | --- |
| Press | Buttons, cards, tabs | Scale 0.97 on pointer-down, `duration-press` | `spring-default` to 1 on release | Colour change only |
| Hover | Controls, rows | Colour, `duration-fast` | Same | Same |
| Disclosure | Logs panel, check settings, form sections | Height by FLIP with `spring-default`, content fade | Same path in reverse | Instant height, fade `duration-base` |
| Menu and popover | Sort, tags, Web menu, Keys menu | Scale 0.96 to 1 and fade, from the control, `spring-snappy` | Fade and scale to 0.98, `duration-fast` | Fade only |
| Modal | Add device, confirmations, host key warning | Scrim fades in. Surface materializes: blur and scale 0.98 to 1, `spring-default` | Same path in reverse, `duration-fast` | Fade only |
| Page change | Devices and Settings | Cross-fade `duration-base` | Same | Same |
| Card to detail | Device card to device detail | The device name and status move from the card to the header (shared item), `spring-move`. A copy flies in a fixed layer above both pages at full opacity; the header item shows when it lands | The header moves back to the card | Cross-fade |
| Session tab open | SSH, RDP, VNC, Web buttons | The tab grows from the button that opened it, `spring-snappy` | The tab closes to its place in the tab strip | Fade |
| Reorder | Sort, filter, live status order | Items move to new places by FLIP, `spring-move`. New items fade and scale from 0.98, `stagger-list` | Items fade, `duration-fast`, and keep their place until the fade ends | Instant order, fade |
| Status change | Device card, table row, status pill | Pill cross-fade `duration-base`. Card edge highlight fades over `duration-highlight` | — | Cross-fade only |
| New heartbeat | Heartbeat bar | Bar moves one cell to the left, `spring-default` | — | Instant |
| New log row | Logs panel | Row comes in at the top, other rows move down (FLIP), highlight fades over `duration-highlight` | — | Instant, highlight remains |
| Chart update | Metric charts | New point comes in from the right. The line moves left continuously | Range change: cross-fade | Instant |
| Loading | Lists, charts, detail tabs | After `threshold-loading`: skeleton with the same geometry. Data replaces it with a cross-fade | — | Same, no shimmer |
| Async action | Save, Copy and other buttons that wait for the hub or the system | After `threshold-loading` the label cross-fades to a pending word (no spinner). On success a check and a done word, held for `duration-highlight`, then the label. The labels share one cell, so the button keeps its width | Failure: the label returns at once and the reason shows beside it | Same |
| Navigation bar collapse | Collapse toggle, resize edge | The bar's width changes at once (MOT-006); the page moves from its old edge to the new one by FLIP, `spring-default`. On expand the names fade in, `duration-base` | Same | Instant, names appear |
| Toast | Results of actions | In from the bottom-right, `spring-default` | Out on the same path | Fade |
| Connection steps | Session start | The steps stand in a reel a little above the middle of the pane. The step that runs is in the middle. The steps that ended roll up over it, each row higher, smaller and fainter, and a step shows only when it starts: it rises into the middle from under it. A row moves to its place on `spring-move`. When a step ends, its mark becomes a check that grows into the node on `spring-snappy`, one ring goes out from it, and its segment under the reel fills on `spring-move`, never before the step ended (MOT-009). While a step runs, a ring goes out from its mark and an arc turns around it, again and again, on `duration-highlight` (MOT-011). The line under the reel says what runs: the old line fades, `duration-fast`, and then the new line rises 6 px into its place on `spring-default`, so the two never print over each other. The reel comes up 16 px into the pane when the start begins. With `prefers-contrast: more` the step that ended last is whole and the older ones are not shown (MAT-006) | — | No ring, no arc, no rise: the rows change place at once, the marks cross-fade in place, the old line fades before the new one, and the segments fill at once |
| Theme change | Settings | Cross-fade of colours `duration-base` | — | Same |

#### 5.7.4 Gestures (direct manipulation)

| Gesture | Platform | Behaviour |
| --- | --- | --- |
| Resize the logs panel | Desktop | The panel edge follows the pointer 1:1. On release, the panel goes to the snap point nearest the projected position: collapsed, 30 % or 60 %. The first open goes to 30 %; later opens go to the last open stop. |
| Resize the navigation bar | Desktop | The edge follows the pointer 1:1 between the icon-only and full widths, with rubber-band resistance past either. On release the bar rests at the width nearest the projected position (collapsed or expanded, NAV-006) and the choice is kept as the toggle's is. The left and right arrow keys on the focused edge collapse and expand it. |
| Reorder session tabs | Desktop | The tab follows the pointer from the grab point. Other tabs move away with `spring-move`. |
| Drag a session tab out of the strip | Desktop | Pops the session out to a new window (RA-002). |
| Dismiss a toast | Desktop and iOS | Swipe right. A fast flick dismisses it even when the distance is short. |
| Sheets | iOS | Sheets follow the finger and use momentum projection to open or close. |
| Swipe actions on a device row | iOS | Swipe left for "Connect" and "Edit". Rubber-band at the end of the actions. |

- **MOT-030.** A drag must keep the offset between the pointer and the item at the grab point. Use Pointer Events with `setPointerCapture`.
- **MOT-031.** On release, the spring must start with the velocity of the pointer.
- **MOT-032.** Choose the snap point from the projected position: position + (velocity ÷ 1000) × d ÷ (1 − d), where d is `projection-deceleration`. Do not choose it from the release position.
- **MOT-033.** At a limit, use rubber-band resistance: (overshoot × size × c) ÷ (size + c × |overshoot|), where c is `rubberband-constant`. Do not stop hard.
- **MOT-034.** Decide between "open" and "close" from the direction of the velocity at release, not only from the position.
- **MOT-035.** Use separate springs for the X axis and the Y axis.

#### 5.7.5 Reduced motion

- **MOT-040.** The client must obey `prefers-reduced-motion: reduce`. Each role in Section 5.7.3 has a reduced-motion form. Reduced motion does not mean no feedback. It means a cross-fade or an instant change in place of movement.
- **MOT-041.** The reduced-motion form must also apply to JavaScript springs and to view transitions. A CSS rule on `*` does not reach them. Read the setting in `apps/client/src/lib/motion/` and give it to each spring.
- **MOT-042.** Nothing must wait for a timer that is only there for an animation.
- **MOT-043.** A later Settings item can let the operator set reduced motion in Anima, separately from the operating system.

#### 5.7.6 Multimodal feedback (iOS)

- **MOT-050.** Use haptic feedback only for: a session that connects, a power action that completes, an error, a snap at the end of a drag, and a notch of the trackpad wheel under the finger (R-464).
- **MOT-051.** The haptic feedback and the visual change must occur in the same frame.
- **MOT-052.** The desktop clients do not play sounds.

### 5.8 Motion verification

At the end of each phase, do a motion audit with the `motion-audit` procedure on synthetic data. Do not use real device data.

- **MV-001.** Measure in WebKit (Playwright WebKit), because Tauri uses WebKit on macOS (WKWebView) and Linux (WebKitGTK). Also measure in Chromium for the web client.
- **MV-002.** Classify each finding with the motion-audit classes: dead swap, blinking exit, layout jump, broken continuity, loader without a handoff, missing feedback, missing direct manipulation, numbers that jump, wrong motion, cross-platform drift and performance.
- **MV-003.** Interrupt each motion during the test: a second click during a motion, Escape during an open, Back during a transition, and two dismissals 60 ms apart.
- **MV-004.** Measure layout shift after each interaction with `getBoundingClientRect()` on each frame. The `layout-shift` observer does not report shifts within 500 ms of input.
- **MV-005.** Delay the API by 400 ms in the test, so that staged loading shows.
- **MV-006.** Check that WebKit supports each view transition that Anima uses. If it does not, use a FLIP animation from the `motion` library.
- **MV-007.** Write the report to `docs/research/motion/` with a ranked list. A reel that shows the top proposals is optional.
- **MV-008.** Gates (CQ-010): transitions must use tokens or the shared motion helpers. Each `@keyframes` rule must be in an allowlist with a reason.

## 6. Devices page

### 6.1 Device list

The Devices page shows all devices as hairline rows (UR-7, D18). The operator can change the rows to a grid of tiles. Under the title, one count line is also the status filter: "12 devices · 1 down · 2 degraded · 8 up"; a count shows only its devices, and again shows all. The list is sorted by status by default, problems first. Sorted by status and not filtered by it, the list has groups, "Needs a look", "In maintenance" and "Up", each with its count. A device that is not up shows its reason, how long it has been so, and a link to its checks where an up device shows its usage, and carries a 2 px status edge. Below 1100 px each row takes two lines; on a phone the usage and reason column goes.

Each device row or tile shows:

- The device name.
- The host name or the IP address, in the monospace font.
- The combined status (DEV-006) and, when it is not Up, its first reason.
- The uptime percentage for the last 24 hours (UI-031).
- A bar for the last 50 heartbeats, labelled "Last 50 checks", with a HelpTip.
- CPU, memory, disk and VRAM usage, each an icon and a word over its value and a thin bar, if metrics are available. Over 85 % the icon and value take the warning colour.
- A Connect icon button for each protocol the device has set up, named by its tooltip and label, and "Wake" when the device can be woken, in a fixed-width column so every row lines up.

- **DEV-001.** The page must show the device list in less than 1 second for 200 devices.
- **DEV-002.** The page must update the status of each device without a full reload.
- **DEV-003.** The operator must be able to filter the list by status, by tag and by name.
- **DEV-004.** The operator must be able to sort the list by name, by status and by uptime.
- **DEV-005.** If there are no devices, the page must show an empty state with the button "Add device".
- **DEV-006.** A device must show one combined status. The status is chosen by this precedence; the first match wins. Every reason that applied must be available in the status HelpTip, in the same order. The precedence is one pure function in the client, and the status badge only displays its result.

  | Order | Status | When |
  | --- | --- | --- |
  | 1 | Maintenance | The device is inside a maintenance window. |
  | 2 | Down | Any enabled check is Down. |
  | 3 | Warning | A security warning is open (host key or certificate changed), or a certificate or domain expires inside the shortest NOT-006 threshold. |
  | 4 | Degraded | Any check is Degraded, or a metric is over its threshold. |
  | 5 | Up | At least one enabled check is Up and nothing above applies. |
  | 6 | Unknown | No enabled check has a result, or every check is paused. |

- **DEV-007.** The grid must fill the width with cards of at least 18 rem. The table must fit its columns at 1280 px without a horizontal scroll bar; the heartbeat column shrinks before any text column.
- **DEV-008.** The toolbar must be one row on a wide window: search, the status filter, the tag filter, the view switch, and "Add device" as the primary button at the trailing end.
- **DEV-009.** Cards in one grid row keep their own height; a card without metrics is shorter, not padded. Every connect action, "Wake" included, uses the same button tone.
- **DEV-026.** Needs attention. When a problem is open, the Devices page must show a "Needs attention" list above the devices. Each problem shows its state, the device, a one-line cause and the time it started. Each problem has one action button that opens the place to fix it. The state of a problem is one word of the page (DEV-006), and one more word, Stale: a check Down is Down; a security warning (DEV-006 order 3) and a daemon token in its last 7 days are Warning; a check Degraded, a disk forecast inside 14 days (MET-021, NOT-008) and a restart loop (CHK-014) are Degraded; metrics stale (MET-018) are Stale; a problem that the hub cannot read is Unknown. Stale and Unknown are never shown as fine, and the list shows no "All clear" before each source answered. When a row holds more than one problem of a device, its first reason explains its state. The list is in the order Down, Warning, Degraded, Stale, Unknown. The hub computes the list, one time, for the client, for the `anima` command and for the MCP tool `anima_fleet_overview` (CMD-030): it gives at most 30 problems, the number of the others, and the number of problems for each state. The page shows as many problems as fit, and the number of the others. The metric alerts (NOT-009), a device offline (NOT-010), flapping (CHK-015) and the drive problems of HWH-004 join the list, each with its word, when each is approved. The operator can dismiss a problem. The hub keeps the start time that the operator dismissed, so the problem shows again when it starts again. With no open problem the list is not shown. A state is never shown by colour alone (UI-003). Sources: Pulse (MIT), `internal/unifiedresources/health.go@e6d4b3a:10-63` and `internal/api/state_summary.go@e6d4b3a:27-55,127-194` (the rules; Pulse's own words are not used); Homebutler (MIT), `web/src/lib/attention.js@9472276:1-17,31-63` (no "All clear" before each source answered). (R-115; changed by R-NEW-needsattention, OD-41. The first form showed "its severity", with no word for it, and the list was one pure function in the client.)
- **DEV-027.** The status filter must show the number of devices in each status, for example "Down 1". Selecting a count filters the list to that status. The counts use tabular figures (UI-025) and stay inside the one toolbar row (DEV-008). (R-115)
- **DEV-026:** A note from the all-in-one sweep of 2026-11-28 (R-NEW-needsattention later changed the requirement and took the first rule into it). Homebutler has two rules for such a list: it shows no "All clear" before each source answered, and "Could not check" never shows as fine. Six end-to-end tests cover them. Source: Higangssh/homebutler@9472276 `web/src/lib/attention.js:1-17,31-63` and `web/e2e/attention.spec.js:31-110` (MIT, copy the tests).
- **DEV-033.** Proposed; not approved (OD-47). Bulk select. The operator can select rows of the device list with a check box on each row and with "Select all shown". Only rows that the filter shows can be selected, and a row that leaves the filter leaves the selection. A bar shows the count and the actions. A batch has at most 500 devices. The hub checks the scope of the whole batch before it changes one device, and refuses all of it when one device is out of scope. A delete asks for the count to be typed (UI-033). Source: openrmm-project/openrmm@daf2740 `openrmm/src/device-bulk.jsx:5-91` and `internal/api/api_devices_bulk.go:78-100` for the rules (AGPL-3.0-only: port the rules from this text, or a ported file stays version 3 only); tyxak/remotepower@f08333b `server/html/static/js/app.js:10094-10200` for the bar (MIT, port). All-in-one sweep, idea 1: 11 of the 20 tools have it. Today the device list has no selection; the only bulk code is the MCP permission screen (`apps/client/src/lib/mcp/BulkActions.svelte`).
- **DEV-034.** Proposed; not approved (OD-47). The first bulk actions run no command on a device: a maintenance window for the selected devices (MW-003), add or remove a tag, wake (RA-031), delete (DEV-014, DEV-015), and, when the rollout of ROL-022 is built, the update of the daemon. Each uses a mutation that exists or that its plan adds. The result shows one line for each device: done, refused with its reason, or not reached. Each action has its `anima` command and its MCP tool (CMD-030); the MCP tool of a delete takes the count in `confirm` (MCP-007). Source: the result for each device from labtether/labtether@1c8f414 `internal/hubapi/bulkpkg/handlers.go:29-31,38-60,189-205` (Apache-2.0, port). The choice of actions is the design of Anima. Work on many machines that runs a command stays with [jobs.md](../proposals/jobs.md) and RT7.
- **DEV-035.** Proposed; not approved (OD-48). Views of the list. A menu "Problems", inside the one row of DEV-008, writes `is:` words into the search: `is:failing`, `is:pending-updates`, `is:restart-needed` (VUL-029 of the CVE watch proposal), `is:offline-30d`. The operator can save a filter as a view: a tab with its count. The hub keeps the views and the chosen columns of the operator. "Group by" makes groups by site or by tag that the operator can close. The address of the page holds the view (`apps/client/src/lib/devices/query.ts`). Source: amidaware/tacticalrmm-web@6f1351a `src/views/DashboardView.vue:280-405` for the menu (Tactical RMM License: idea only); the view tabs of semaphoreui/semaphore@fd6562b (MIT, idea). All-in-one sweep, idea 20. Today the address holds `view`, `q`, `status`, `tag`, `site` and `sort`.
- **DEV-036.** Proposed; not approved (OD-48). Smart tags. A smart tag has a rule over facts that the hub holds: the operating system, the distribution (DEV-016), the daemon version (ROL-051), the site and the fields of DEV-038. A rule is a tree of conditions (a fact, an operator, a value) joined with AND and OR, with no SQL. The hub evaluates the rule again when a fact changes. A smart tag can be the target of a maintenance window (MW-003), of a bulk action (DEV-034), of a rollout step and of the device set of an agent key (MCP-044 of [cli-mcp-plan.md](../plans/cli-mcp-plan.md)). A check that is attached to a tag runs once for each member, and a device can have an exception. Source: fleetdm/fleet@99425786d `server/fleet/labels.go:24-105` for the tree (MIT, port); checks by tag from tyxak/remotepower@f08333b `server/cgi-bin/api.py:7768-7839` (MIT, idea) and amidaware/tacticalrmm@271759a `api/tacticalrmm/automation/models.py:21-41,236-375` (Tactical RMM License: idea only). All-in-one sweep, idea 23. Today tags and sites are plain labels; a tag is already a target of a maintenance window (`crates/hub/src/fleet/maintenance/model.rs:140-160`).
- **DEV-037.** Approved (R-NEW-firstrunnote, OD-49). First run. Until the operator closes it, the Devices page shows a checklist whose steps tick by themselves from the state of the hub: the first device, a channel that delivered a test (NOT-004), a backup (FND-013 of [coordinator-standby.md](../proposals/coordinator-standby.md)). The first step that is not done is the one primary button of the page. The steps are data with a version, so that a new step shows again. Source: labtether/labtether@1c8f414 `web/console/app/components/AddDeviceModal/firstRunSteps.ts:38-60` (Apache-2.0, port). All-in-one sweep, idea 14. R-115 listed "a first-run checklist" as later work; R-NEW-firstrunnote moves it into this specification. R-057 (the setup screen that replaces the SSH steps) does not change. FND-013 is not approved (OD-FND-5), so the backup step has nothing to open until it is. The step that joins a machine is idea 25 of the mesh VPN sweep.

### 6.2 Add or edit a device

The operator uses a form to add or edit a device. The form has these fields:

| Field | Type | Required | Default |
| --- | --- | --- | --- |
| Name | Text | Yes | — |
| Host | Host name or IP address | Yes | — |
| Tags | List of text | No | Empty |
| Operating system | Linux, macOS, Windows, Other | No | Other |
| SSH | On or off, port, credential | No | Off, port 22 |
| RDP | On or off, port, credential, security mode | No | Off, port 3389 |
| Checks | List of checks (Section 6.4) | No | One ICMP check |
| Metrics source | None, SSH | No | None |

- **DEV-010.** The form must validate the host before the operator saves the device.
- **DEV-011.** The form must show a password field as hidden text.
- **DEV-012.** The operator must be able to use an SSH private key in place of a password.
- **DEV-013.** The operator must be able to test the connection before the operator saves the device.
- **DEV-014.** The operator must confirm before Anima deletes a device.
- **DEV-015.** When the operator deletes a device, the hub must delete its credentials, checks, heartbeats and metrics.
- **DEV-016.** The operator does not enter the Linux distribution. With each SSH metrics collection of a Linux device, the hub must read the `ID` of `/etc/os-release` and store it when it is a short lower-case token (`[a-z0-9._-]`, 1 to 32 characters). A failed read must leave the stored value as it is and must not fail the collection. The client must show the logo of the distribution beside the device.
- **DEV-025.** The operator need not choose the operating system of a device whose metrics come over SSH. When such a device's operating system is Other, each metrics round must first run `uname -s` over the device's SSH credential. An answer of `Linux` stores Linux and `Darwin` stores macOS, and the device is collected from the next round. Only an exact `Linux` or `Darwin` with the white space around it removed counts: the answer is the device's text. Any other answer, or a failed read, must leave the stored value as it is, must not fail the round and must not raise a device event. The hub never changes an operating system that the operator chose (Linux, macOS, Windows).
- **DEV-038.** Approved (R-NEW-firstrunnote, OD-49). Each device has a note: free text of at most 1,024 characters. The Overview tab edits it in place (corrected 2026-11-28: the text cited DEV-028, which is the rule of the Settings tab), the list shows it as the tooltip of the name, and DEV-034 can set it for many devices. The MCP device reads return it as text of the operator (MCP-008, MCP-046 of [cli-mcp-plan.md](../plans/cli-mcp-plan.md)). A later step adds typed fields, for example the owner, the rack and the end of the warranty, that the filters of DEV-035 can use. Source: tyxak/remotepower@f08333b `server/cgi-bin/api.py:16293-16305` and `docs/features.md:45,53` (MIT, port). All-in-one sweep, idea 5. Today `type Device` in `contracts/schema.graphql` has no note and no field of this kind; the note changes K1 and K2 (CON-001, R-NEW-firstrunnote) and gets its `anima` command and MCP tool (CMD-030). The setting of many notes waits for DEV-034 (OD-47), and the MCP reads return the note when MCP-046 is approved (OD-CMD3).

### 6.3 Remote access

The operator clicks "SSH" or "RDP" on a device card to start a session.

Session procedure:

1. The client sends a session request to the hub.
2. The hub reads the credential and the connection settings of the device.
3. SSH: the hub connects to the device itself (R-062, K4 Section 8). RDP and VNC: the hub opens a connection to the gateway, and the gateway connects to the device.
4. The hub sends the stream to the client through the WebSocket tunnel: terminal bytes for SSH, the Guacamole stream for RDP and VNC.
5. The client shows the session in a new tab in the main window.

- **RA-001.** The client must show each session in a tab. The operator must be able to open more than one session.
- **RA-002.** The operator must be able to move a session tab into a separate window on desktop. Pop-out is for the desktop client only. The web client has no pop-out, no web view tab (use WEB-011), no updates, no log folder, no This Mac, no System Settings button and no hub address field. (D-5, R-081)
- **RA-003.** An SSH session must support copy and paste, terminal resize and a scroll-back buffer.
- **RA-004.** An RDP session must change its resolution when the operator changes the window size.
- **RA-005.** An RDP session must support the clipboard in text format.
- **RA-006.** The client must send special key combinations, for example Ctrl+Alt+Delete, from a menu.
- **RA-007.** If the connection stops, the client must show the reason and a "Reconnect" button.
- **RA-008.** The hub must record the start time, the end time and the device of each session. The hub must not record the session content. (R-111, R-113)

#### 6.3.1 SSH settings (Phase 1)

Since R-062 the hub opens the SSH connection and the client draws the terminal (K4 Section 8). The middle column names the setting as guacd called it; the hub and the client apply the same values.

| Setting | Gateway parameter | Default |
| --- | --- | --- |
| Private key and passphrase | `private-key`, `passphrase` | — |
| SSH certificate | `public-key` | — |
| Host key | `host-key` (from SEC-006) | Recorded at first connection |
| Command to run at start | `command` | Login shell |
| Keepalive interval | `server-alive-interval` | 30 seconds |
| Colour scheme | `color-scheme` | Nord (custom scheme) |
| Font and size | `font-name`, `font-size` | `OpenDyslexicM Nerd Font Mono`, 12 |
| Scroll-back lines | `scrollback` | 5000 |
| Terminal type | `terminal-type` | `xterm-256color` |

- **RA-010.** The SSH terminal uses a colour scheme from the Nord tokens in Section 5.1 (R-062: the client's xterm.js theme; before, the gateway's custom colour scheme).
- **RA-011.** The client renders SSH sessions with xterm.js, from the terminal bytes the hub relays (R-062, K4 Section 8). The terminal uses OpenDyslexicM Nerd Font Mono, which the client ships, and the Nord colours from the tokens (RA-010). The gateway image no longer needs the terminal font for SSH.

#### 6.3.2 RDP settings (Phase 2)

| Setting | Gateway parameter | Default |
| --- | --- | --- |
| Security mode | `security` | `nla` |
| Server certificate | `cert-tofu`, `cert-fingerprints` | Record at first connection |
| Ignore certificate | `ignore-cert` | Off |
| Remote Desktop Gateway | `gateway-hostname`, `gateway-port`, `gateway-username`, `gateway-password`, `gateway-domain` | Off |
| Resize method | `resize-method` | `display-update` |
| Audio out | `disable-audio` | On |
| Microphone | `enable-audio-input` | Off |
| Shared drive | `enable-drive`, `drive-path` | Off |
| RemoteApp | `remote-app`, `remote-app-dir`, `remote-app-args` | Off |
| Performance | Wallpaper, theming and GFX flags | Gateway defaults |

- **RA-020.** The client must show a warning badge on a device that uses `ignore-cert`, `security=rdp`, VNC without TLS or Telnet.
- **RA-021.** The hub must use a separate `drive-path` for each device. Do not share one drive folder between devices.

#### 6.3.3 Other remote access functions

| Function | Phase | Requirement |
| --- | --- | --- |
| VNC sessions | 2 | **RA-030.** The operator must be able to add VNC to a device. Use VNC for the graphical desktop of a Linux or macOS device (macOS Screen Sharing is VNC-compatible). The device card and header must show a "VNC" button when VNC is set up. |
| Wake-on-LAN | 2 | **RA-031.** The operator must be able to record the MAC address of a device. If the device is Down, the hub must send a Wake-on-LAN packet before it connects. |
| SFTP file transfer | 2 | **RA-032.** An SSH session must have a file panel for upload and download through SFTP. The operator must be able to set upload off and download off for each device. |
| Clipboard control | 2 | **RA-033.** The operator must be able to set copy off and paste off for each device. |
| Live sessions | 2 | **RA-034.** The client must show a list of live sessions. The operator must be able to stop a live session. |
| Session sharing | Deferred | **RA-035.** Deferred (R-111). Anima is for the operator's own use of their own resources. No share links, no viewers without an operator account, and no sign-in exception for viewers. |
| Concurrency limit | 3 | **RA-036.** The operator must be able to set a maximum number of sessions for each device. |
| Idle limit | 3 | **RA-037.** An SSH session with no operator input for the idle limit must end. Only keystrokes and paste count as input. The default limit is 60 minutes. The operator can change the limit for each device or set it off. One minute before the end, the session tab must show a notice with a "Stay connected" button. The end reason is "Idle" (RA-007). (R-115) Exception (R-432): a holder-backed session of the attachable session layer ([agent-threads.md](../proposals/agent-threads.md) Section 4.15), including the in-app SSH tab on an enrolled machine that runs the holder, is not ended by this idle limit; it runs until the operator stops it or the holder ends. The client must show a list of those running sessions and an explicit Stop control. RA-037 stays for an SSH session that is not holder-backed. |
| Safe upload | 3 | **RA-038.** An SFTP upload must write to a temporary name in the target folder. The hub renames it to the target name when all bytes arrive. If the upload fails or stops, the hub must remove the temporary file. An upload must never leave a partial file at the target name. When the device's SFTP server reports free space, the hub must refuse an upload larger than the free space before it sends a byte. (R-115) |
| Session recording | Deferred | **RA-040.** Deferred (R-113). Anima is for the operator's own use of their own resources, and a recording would store the most sensitive content, such as passwords and tokens shown in a terminal. The hub records no session content (RA-008). |
| Recording playback | Deferred | **RA-041.** Deferred with RA-040 (R-113). |
| Touch input | 5 | **RA-050.** The iOS client must have the on-screen keyboard, text input mode, touchpad mouse mode and pinch zoom. The trackpad must have a scroll wheel in its middle: a finger that lands on the wheel and moves up or down must scroll the remote screen, one notch of a mouse wheel for each 14 px, with the content following the finger; a fast release must let the wheel coast and slow down; a tap on the wheel must click as a tap on the rest of the trackpad does (R-462). |
| Saved commands | Not approved | **RA-051.** Proposed (OD-50). The operator can keep named commands, each with an operating system filter, a group and an order, and import and export them as one file. In an SSH session a saved command is typed at the prompt with no Enter: the operator reads it and presses Enter. The hub keeps the commands and never sends one to a device by itself (MET-020, MCP-006). Source: gnmyt/Nexterm@3056cf289 `server/models/Snippet.js:4-44` (MIT, port); groups and the import from 1Panel-dev/1Panel@f179365b8 `core/app/service/command.go:35-131` (GPL-3.0, idea). Both tools send Enter: the typing with no Enter is the design of Anima. All-in-one sweep, idea 8. Today there is none: `snippet` in `apps/client/src/lib/sessions` is the Svelte snippet only. |
| Broadcast typing | Not approved | **RA-052.** Proposed (OD-50). When the operator ticks a box, the text typed in one terminal also goes to each open SSH tab that the operator chose. Each target tab shows a strong mark, and the source tab lists the targets. A person types: no tool and no API key can use it. Source: gnmyt/Nexterm@3056cf289 `client/src/pages/Servers/components/ViewContainer/renderer/XtermRenderer.jsx:695-706` (MIT, port). All-in-one sweep, idea 33. |
| Password prompt | Approved as changed; phase not set | **RA-053.** Approved as changed (R-NEW-sudopassword, OD-51). In an SSH terminal of the client, the person can have the hub type the stored password of the device into the session; the client never receives it (SEC-005). The action exists only for a device whose stored SSH credential is a password (`crates/hub/src/fleet/credentials/ssh.rs`); with a private key there is nothing to type, and the client shows no action. When the output shows a `sudo` prompt or a password prompt, the client may suggest the action, but the prompt is only a hint, and the hub types only after a tap. The first tap in each session asks for a confirmation that names the device and says that the program that reads the input of the terminal gets the password, also a different computer that the person reached from this session. Each use is in the audit log with the device, the session and the person, and no value (LOG-007). It is refused in a session of an agent. The hub call is new in K1 and needs its ruling (CON-001). There is no command and no MCP tool, and Section 7 of [cli-mcp-plan.md](../plans/cli-mcp-plan.md) gives the reason (CMD-030). Before the build, a security review of session input is written in [security-findings.md](../security-findings.md): it covers a false prompt, a session opened inside the session (`ssh`, `su`), a program that shows what it reads, and the logs. Source: gnmyt/Nexterm@3056cf2 `server/controllers/serverSession.js:501-545` (MIT, idea: a paste on a click, refused in an automated session, written to the audit log). All-in-one sweep, idea 28. |
| Automatic reconnect | Approved as changed; phase not set | **RA-054.** Approved as changed (R-NEW-autoreconnect, OD-52). After a drop that can be retried, the client must connect again by itself, with steps of back-off and with jitter, and show "Reconnecting". A drop can be retried only when the connection to the hub was lost with no reason, or when the session ended with TIMEOUT, HUB_SHUTDOWN or GATEWAY_ERROR of `SessionEndReason`. The client never tries again after OPERATOR, REMOTE_CLOSED, AUTH_FAILED, HOST_KEY_MISMATCH, SERVER_CERTIFICATE_MISMATCH, PROTOCOL_ERROR or VNC_USER_NAME_NOT_USED, after the idle end of RA-037, or when the hub refuses the token ("Sign in again"). A refusal with the session limit of RA-036 counts as a reason to try again, because the dropped session stays live until the hub ends it with TIMEOUT after 15 s of silence (`crates/hub/src/fleet/sessions/start/limit.rs`); this needs no change of the contract. The client tries at most 10 times and then shows the Reconnect button of RA-007, which stays for each failure that cannot be retried. On a phone the tries wait until the link is Up (MOB-058). The sessions and the hub socket (`apps/client/src/lib/hub/socket/socket.ts`, which backs off today with no jitter) use one helper for the back-off. When the held session of THR-151 is built, a reconnect on an enrolled machine finds the program again; until then, and on a plain SSH device, each reconnect opens a new shell. Source: Termix-SSH/Mobile@1244705 `src/core/transport/reconnect.ts:5-23` (Apache-2.0, copy of `reconnectDelay` only, with its notice: steps of 0, 1, 2, 4, 8, 15 and 30 s with a jitter of 20 %; not `isRetryable`, which decides from the text of an error). All-in-one sweep, idea 15. Today the client reconnects a session only when the person taps the "Reconnect" button of RA-007 (`apps/client/src/lib/sessions/view/EndedPanel.svelte:32-35`). |
| Resumable transfer | Not approved | **RA-055.** Not approved (R-NEW-autoreconnect, OD-52, 2026-12-02); rewritten, and asked again when RA-038 is built. Proposal: a transfer of the file panel (RA-032) goes in parts of 8 MiB, and continues from the last good part after a reload or a dropped connection. The hash of each part is a design of Anima: the text must say who checks it on the device, because SFTP has no command for a hash. To continue, the hub keeps the partial file under its temporary name after a drop, for a limit of time that this text must give, and removes it after that, when the device leaves the hub, and when upload is turned off; the name cannot be guessed. This amends RA-038, which removes the temporary file when an upload fails or stops, and needs its own ruling. The file tunnel (K4 Section 9 of [contracts/tunnel.md](../../contracts/tunnel.md)) has no offset, part or hash, so the new messages need a ruling on the contract (CON-001). The text must also say how the client gets the local file again after a reload, and that the state it keeps for a resume holds no secret. Today RA-038 is not built: an upload writes the target name and removes it when the upload fails or stops (`crates/hub/src/fleet/sessions/files/device.rs`, `files/relay.rs`). Source: amidaware/tacticalrmm-web@6f1351a `src/services/fileTransfer/resume.ts:1-60` and `upload.ts:253-389` (Tactical RMM License: idea only; it keeps one SHA-256 of the whole file and continues from the offset that the server gives). All-in-one sweep, idea 35. |

#### 6.3.4 Web interfaces

Many devices have a web interface for administration, for example Proxmox VE on port 8006 or Home Assistant on port 8123. The operator can open these interfaces in Anima, as with SSH, RDP and VNC.

| Field | Values | Default |
| --- | --- | --- |
| Label | Text, for example "Proxmox VE" | The host name |
| URL | An `http` or `https` URL | — |
| Open in | Anima tab, or system browser | Anima tab |

- **WEB-001.** A device can have zero or more web interfaces.
- **WEB-002.** The hub must suggest a web interface for each HTTP(S) check of the device. The operator must accept a suggestion before Anima shows it.
- **WEB-003.** The device card, the table row and the device detail header must show a "Web" button when the device has a web interface. If the device has more than one web interface, the button must open a menu with the label and the URL of each one.
- **WEB-004.** On desktop, the client must open the web interface in a session tab with an embedded Tauri web view. Do not use an `iframe`, because many interfaces do not permit embedding. The web view connects directly to the device, because the client is on the same network (Section 4.1).
- **WEB-011.** The web client (Phase 3) must open a web interface in a new browser tab. It connects directly to the device.
- **WEB-005.** The session tab must have a toolbar with: back, forward, reload, the URL, the TLS status, "Open in system browser" and "Pop out".
- **WEB-006.** The web view must use a separate data store for each device. Cookies and storage from one device must not be available to a different device or to the Anima interface.
- **WEB-007.** The web view must not have access to the Tauri commands of the client.
- **WEB-008.** For an `https` URL with a certificate that is not trusted, the client must show the SHA-256 fingerprint at the first visit. The operator must accept the certificate for this device. The client must then pin this fingerprint. If the fingerprint changes, the client must stop and show a warning, as in SEC-007.
- **WEB-009.** The audit log must record each accepted certificate.
- **WEB-010.** If the device is Down, the session tab must show an error page with the reason and a "Reload" button.
- **WEB-012.** Proposed; not approved (OD-53). The hub must name the program that listens on a port of a device from a table of known services: the image names, the default port, the health path and an icon name. It matches the image of the container first, because two programs can use one port (8096 is Jellyfin and also Emby). For a named service the client offers a check and a web interface (WEB-002); it never makes them by itself. Source: labtether/labtether@1c8f414 `internal/serviceregistry/registry.go:3-60` and `registry_lookup.go:7-57` (Apache-2.0: copy the data, 172 entries, with its notice; it has icon names, not icon files). All-in-one sweep, idea 29. Today WEB-002 suggests from HTTP checks (`crates/hub/src/fleet/web_interfaces/suggestion.rs`) and the containers give their published ports; nothing names a port. The list of the ports that listen is DEV-031 of the monitoring sweep.

#### 6.3.5 Connection troubleshooter

RA-056 to RA-059 are approved as changed (R-NEW-troubleshooter, OD-66, 2026-12-02). They are not built. Source: the agent multiplexer sweep of 2026-11-28 (the vault note Ideas from Agent Multiplexers, item 33).

When a session does not start or stops, the client shows one reason (RA-007), and the connection test gives one of six outcomes (DEV-013). Neither says which part of the path failed. The troubleshooter tests the path in parts.

- **RA-056.** Approved as changed (R-NEW-troubleshooter, OD-66). The client must have the action "Troubleshoot connection" on a device and on the error of a session tab (RA-007, WEB-010). The action must test four hops in this order and show one row for each: (1) the client to the hub: on a phone, the state of the link of MOB-058 of [mobile-plan.md](../plans/mobile-plan.md), with "Sign in again" kept apart from "Join again"; on a desktop with the link, the `status` of LNK-028 of [one-click-plan.md](../plans/one-click/one-click-plan.md); and the relay of the hub (HMD-083 of [hosted-mode.md](../proposals/hosted-mode.md)) when the client goes through it, which shows "Unknown" until HMD-083 is built; (2) the hub to its private network (the status of its VPN node, VPN-008, or of the link); (3) the network to the device (the path, direct or relayed, and the subnet router of the site, VPN-005 and VPN-009; for a link device, its path and relay with the reports of LNK-018 and LNK-019); (4) the service on the device (the port, the host key and the sign-in, as in the connection test of DEV-013). Each row says "Passed", "Failed" or "Unknown". "Unknown" is for a hop that has no data, for example a device that is not in the VPN. The test stops at the first hop that failed and marks the hops after it "Not tested".
- **RA-057.** Approved as changed (R-NEW-troubleshooter, OD-66). For the first hop that failed, the client must give one next step from a fixed list, for example "Start the VPN on this computer", "The subnet router of the site is offline" or "The device refused the credential". The list is not a second list: where a hop fails for a cause that CMD-039 of [cli-mcp-plan.md](../plans/cli-mcp-plan.md) names (R-NEW-linkwhy), the row uses its code and its repair in one line, and for a relayed path it uses the reasons of LNK-018 and LNK-019; a code that the client does not know shows as Unknown. The row shows only the fixed next step, never text that the hub, the device or the network sent. Today the connection test shows the `message` of the hub for a device that does not answer and for a refused credential (`apps/client/src/lib/devices/form/connection-test.ts:42-48`); the troubleshooter does not.
- **RA-058.** Approved as changed (R-NEW-troubleshooter, OD-66). "Copy report" must copy the rows, their times, the versions of the client, the hub and the daemon, the version of `anima-link` for a link device (LNK-012), and the end reason of the session (`SessionEndReason`). The report is made only from the fixed rows, codes, times and versions, with no free text from the device or the network. A pure function must make the text, and as a second guard it must remove each user name, each key, each token and each address that is not private before the text leaves the function (LOG-007). The function is a copy of `sanitizeConnectionDiagnosticText` of VS Code with its MIT notice; its patterns remove authorization headers, user names in URLs, query strings, `token=` and `password=` pairs and GitHub tokens, but not user names in general, SSH keys or IP addresses, so Anima adds its own patterns for those, with tests. K1 has no version of the hub today; its field is part of the ruling of RA-059. The client must not send the report to a different place.
- **RA-059.** Approved as changed (R-NEW-troubleshooter, OD-66). The hub must do the tests of hops 2 to 4 and give the result in its API, then in `anima device troubleshoot <device>` and in the MCP read tool `anima_device_troubleshoot` (CMD-030; [cli-mcp-plan.md](../plans/cli-mcp-plan.md) Section 15.2 reserves the names). The type of the result, the field of the version of the hub and the call of a live hop 4 are new in K1 and need their ruling (CON-001). A live hop 4 signs in to the device, so it is a mutation, and the hub refuses it to an API key: the client runs it with a login or a browser token, and the command only with a login token. This does not change `testConnection`, which signs in with the stored credential and is open to an API key today (`crates/hub/src/fleet/access/tests/key_roots.rs:56`). The MCP tool gives hop 4 only from the last check or session of the device: it opens no connection to the service (MCP-006) and accepts no host key (MCP-005). The tests change no setting on the device (MET-002). A live hop 4 leaves a sign-in in the log of the device, as the connection test of DEV-013 does, and that is accepted.

Evidence for RA-056 to RA-059 (checked 2026-12-02). The connection test has six outcomes and no hop (`apps/client/src/lib/devices/form/connection-test.ts:29-50`). The end reasons of a session are in `contracts/schema.graphql:2756-2770`. The data of hops 2 and 3 is in K1 today: the VPN picture (`schema.graphql:134-201`) and the path and the relay of a link device (`LinkDevice`). The daemon version is `Device.daemonVersion`; no field gives the version of the hub. The new fields of the result are a change of the hub API in `contracts/schema.graphql` (K1), which needs a ruling (CON-001). Source: VS Code has a "Troubleshoot Connection" page that gives the last connection step, the versions and a next step; its help text describes the page (`src/vs/sessions/contrib/providers/remoteAgentHost/electron-browser/remotes.contribution.ts@5b559f5:179-180`). It has a fixed list of close reasons (`src/vs/platform/agentHost/common/connectionDiagnostics.ts@5b559f5:12-17`) and a pure redaction function for the copied text (`connectionDiagnostics.ts@5b559f5:76-88`). Its licence is MIT. The list of hops is an idea. The redaction function is copied with the MIT notice, and Anima adds its own patterns (RA-058).

#### 6.3.6 From the remote access sweep (2026-11-28; not approved)

The remote access sweep of 2026-11-28 read 19 tools in their source and 9 closed products in their documents (the note "Ideas from Remote Access" of the business vault; checked against `origin/dev` at `3ff9f95ba`). Each requirement in this section is Not approved unless its text names its ruling. The open decisions OD-69 to OD-82 of Section 11 hold the questions. "Idea N" is the row of the ranked list in that note. Nobody tested these items on a device. A likely defect of the Mac keys in built code is a work item, not a requirement: [DEF-018](../work-items/defects/DEF-018.md).

Sessions that survive a drop (OD-69):

- **RA-060.** Approved as changed (R-NEW-reconnectkeys, OD-69). Reconnect triggers. RA-054 connects again by itself after a drop that can be retried, with back-off steps. In addition, a trigger starts the next try of RA-054 at once, within its limit of 10 tries and its rules on what can be retried. On a desktop, the triggers are the `online` event of the system and the tab becoming visible again. On a phone, the trigger is the state Up of the link of MOB-058 of [mobile-plan.md](../plans/mobile-plan.md), not the `online` event of the browser, which does not say that the link is back. Each try gets a new single-use ticket (K4 Section 1). During the tries the tab keeps a copy of the last frame in memory, dimmed, with "Reconnecting", and drops it when the session ends for good. The client must not try again after an end that cannot be retried (RA-054). It must not send again input from before the drop. RA-007 stays for an end that the client cannot retry. Today: a manual "Reconnect" only (`apps/client/src/lib/sessions/view/EndedPanel.svelte`); the display is drawn only while the session is ready, and the connection panels replace it on a drop (`apps/client/src/lib/sessions/view/remote/RemoteView.svelte:279-298`); the hub socket already tries again when the page shows (`apps/client/src/lib/hub/socket/socket.ts:95-99`). Source: selkies-project/selkies@efa77f0 `web/selkies-web-core/selkies-ws-core.ts:9547-9552` (MPL-2.0, idea only: the `online` event); burakgon/OpenScreens@0be57b6 `Vendor/rootshell-vnc/Sources/rootshellVNC/API/VNCSession.swift:4365-4378` (MIT, idea: the return from the background, which a web view sees as `visibilitychange`); kunkundi/crossdesk@26b5650 `apps/ios/CrossDeskMobile/RemoteSessionModel.swift:442-449` (GPL-3.0-only, idea only). Idea 1.
- **RA-061.** Approved as changed (R-NEW-reconnectkeys, OD-69). Held keys. The relay of the hub must record each key and each button that is down, from the `key` and `mouse` instructions that it forwards (K4 Section 4), for VNC and RDP and for either gateway. Before the hub closes its connection to the gateway, for any reason, it must send a release for each of them. This changes Sections 4 and 5 of K4 ([contracts/tunnel.md](../../contracts/tunnel.md)) and needs its ruling (CON-001). The release after a resize in Anima's gateway stays. The release when the input moves to a different client waits for RA-078 (OD-78), because that cannot happen before it: each session has its own connection to the gateway. After a reconnect (RA-054, RA-060) and when the tab comes back to the front, the client must send the state of the modifiers again before the next key. Not verified: whether xrdp, the VNC servers and macOS keep a key down after a connection closes; the release is a guard. Today: Anima's gateway releases the held keys and buttons of RDP only when a resize ends (`crates/anima-gateway/src/rdp/device.rs:100-104,143-151`), VNC keeps no record, and a hub with guacd 1.6.0 has no record that Anima can change. The client releases a key on unbind, blur and loss of focus, which a phone that dropped cannot send. Source: games-on-whales/wolf@10f286b `src/core/src/platforms/linux/virtual-display/gst-wayland-display.cpp:196-205` (MIT, idea: each pressed key is released when the keyboard ends); m1k1o/neko@259d370 `server/internal/api/room/control.go:62-71` (Apache-2.0, idea: the keys are reset when control is released). Idea 4.

Keys and text (OD-70 and OD-71):

- **RA-062.** Not approved (OD-70). UTF-8 clipboard over VNC. The gateway must send and receive clipboard text as UTF-8 with the Extended Clipboard pseudo-encoding when the server offers it. Else it uses Latin-1, as today, or a different fallback encoding that the operator sets for the device. Today: Latin-1 both ways, and "?" for each other character (`crates/anima-gateway/src/vnc/requests.rs:47-56`). Source: the RFB Extended Clipboard specification (idea). The framing code of TigerVNC and KasmVNC is GPL-2.0, so take the framing from the specification. Idea 7.
- **RA-063.** Not approved (OD-70). Type the clipboard. The session menu must have "Type the clipboard". It sends the text as key strokes, for a sign-in screen or a server with no clipboard. It types at most 2,000 characters, shows the progress and has a Cancel button. Paste off (RA-033) also stops it. Today: the phone text field sends one key for each character (`apps/client/src/lib/sessions/view/remote/touch/TouchText.svelte`), and the desktop paste sends Ctrl+V. Source: Ylianst/MeshCentral@f606944 (Apache-2.0, idea; its dialog has no progress and no Cancel). Idea 8.
- **RA-064.** Not approved (OD-70). Keyboard layouts on RDP. The operator can set the keyboard layout of an RDP device. The gateway must then send the scancodes of that layout, as the `server-layout` parameter of `guacd` does. Today: a US table with a Unicode fallback (`crates/anima-gateway/src/rdp/keys.rs`; [s2-rdp-tasks.md](../plans/one-click/s2-rdp-tasks.md), "Keyboard layouts other than US"). Source: apache/guacamole-server@bb1ba8e `src/protocols/rdp/keyboard.c:562-588` and its keymap tables (Apache-2.0, copy the maps with the notice). The route of Warpgate, which sends the physical scancode with the keysym, changes K4 (CON-001). It is not in this requirement. Idea 21.
- **RA-065.** Approved (R-NEW-commandkey, OD-71 option A2). Command to a Mac. For a VNC device whose server announces `RFB 003.889` (macOS), the Command key must reach the device as Command: the session sends Command as `Super_L` or `Super_R`, because Apple's server reads `Meta_L` and `Meta_R` as Option, and the Option key goes as `Meta_L` or `Meta_R` (DEF-018); the map also takes `Hyper_L` and `Hyper_R` as Option (RA-066, R-NEW-guacbump). The browser gives Command as Meta (guacamole-common-js 1.5.5, `apps/client/src/lib/sessions/tunnel/vendor/guacamole.js:6889-6890,7011`), so a Command that is let through with no map would press Option. These keys stay with the operator's computer: Cmd+V while paste is on (it pastes through the paste event of RA-033, and the device then gets Command+V), Cmd+Q, Cmd+W and Cmd+Tab, and the Command shortcuts of Anima.ing in a session pane (a keep-list, written with the task). For a Windows or Linux device, the operator can turn on a swap of Command to Ctrl; it is off by default. This changes, for Macs only, the built choice that keeps Meta and Super on the operator's computer (`SYSTEM_MODIFIERS` in `apps/client/src/lib/sessions/view/guacamole/keys.ts`; the tests "keyFilter (D-8)" change with it). It is built in the same change as the remap of DEF-018 and is then checked on a Mac. Where the map is done (in the gateway, which knows the server, `crates/anima-gateway/src/vnc/sign_in.rs:14,149`, or in the client, which then needs the kind of the device) is chosen with the task; a change of K4 needs a ruling (CON-001). Sources: burakgon/OpenScreens@0be57b6 `Packages/OpenScreensKit/Sources/OpenScreensCore/Input/RemoteKeys.swift:44-56,71-73` (MIT, port); apache/guacamole-server `dd2038a7` (GUACAMOLE-2313, in `staging/1.6.1`) `src/protocols/vnc/input.c:60-74`, "Command_L (Meta_L) -> Super_L" (Apache-2.0). The key table of Apple's server is in the vault note "Ideas from Apple Screen Sharing"; Apple does not document it. Not tested on a Mac. Idea 2.

The library of the session view (OD-72):

- **RA-066.** Approved (R-NEW-guacbump, OD-72, the options A and E together). The library of the session view moves in three steps. (1) Until then the client keeps the vendored guacamole-common-js 1.5.5, and Anima.ing makes the Mac key corrections itself: Command as Super, Option as Meta and the paste (RA-065, DEF-018). The map of these keys also takes `Hyper_L` and `Hyper_R` (0xFFED, 0xFFEE) as Option, the keys that 1.6.1 is expected to send for Option, so that the move does not drop Option. Anima.ing does not write its own corrections for Caps Lock, AltGr or Command and click. (2) When Apache publishes a signed source release of 1.6.1, the client must use it in place of 1.5.5 under the rules of R-045: byte for byte, with the new SHA-256, the check of its GPG signature against the KEYS file of Apache, and the comparison with the source. The parser fix of 1.5.2 and the test of R-046 (no forged instruction from characters outside the basic plane) must stay, and `guacamole.d.ts` is changed with it. The move is then checked on a Mac, with DEF-018 and RA-065. (3) After the move, each map in Anima.ing that 1.6.1 now does itself is removed, so that no key is mapped two times. Version 1.6.1 has the fixes for Caps Lock on a Mac, AltGr, Mac keys, Command and click, and characters outside the basic plane; version 1.6.0 has none of them. Source: apache/guacamole-client, the branch `staging/1.6.1` (head `ed773082a`, 2026-10-14), not released on 2026-11-28 (Apache-2.0, copy). The keys of 1.6.1 are inferred from guacd, `apache/guacamole-server` `dd2038a7` `src/protocols/vnc/input.c:68-69` ("Option_L (Hyper_L) -> Alt_L"); the client source was not read, so step 1 may need a change at the move. Idea 13.

Picture quality (OD-73):

- **RA-067.** Approved as changed (R-NEW-sessionmetrics, OD-73). Session quality. It is built first of RA-067 to RA-069, because CMD-043 and MCP-057 of [cli-mcp-plan.md](../plans/cli-mcp-plan.md) wait for it. The session toolbar must show the round trip to the hub and to the device, the processing lag, the frames each second, the dropped frames, the bytes each second, and the path, Direct or Relayed, of the link (LNK-006) or of the VPN (VPN-005). Each number has a named source. The client measures the round trip to the hub from the `ping` that its tunnel already sends every 500 ms and that the hub answers (K4 Section 4), with no change of the contract. Anima's gateway gives the processing lag and its own round trip from the answers to `sync`, a port of guacamole-server into `crates/anima-gateway/src/frames/pacing.rs` with the Apache notice; on a hub with guacd, which computes them but does not give them to the hub, they show Unknown. The round trip to the device comes from the latency of LNK-019 for a link device and is Unknown otherwise. The client measures the frames, the dropped frames and the bytes. When a number is bad, the toolbar must show one line that names the slow part, for example "Slow network to the hub". The numbers from the gateway to the client and the report from the client to the hub change K4 ([contracts/tunnel.md](../../contracts/tunnel.md)), and the summary of CMD-043 changes K1; one ruling covers them (CON-001). Today: the link's path report exists (LNK-006); no session shows a number, and the toolbar has only a notice slot. Source: apache/guacamole-server@bb1ba8e `src/libguac/user-handlers.c:120-151`, the processing lag and the round trip from the `sync` replies (Apache-2.0, port); the two parts of the path from gravitational/teleport@1283425 (AGPL-3.0, idea). Idea 3.
- **RA-068.** Approved as changed (R-NEW-sessionmetrics, OD-73). Sharpen when still. For Anima's gateway only, on a local hub: when an area that the gateway sent as JPEG stays the same for 5 s, the gateway must send it again as lossless PNG. Only areas that look like a photograph go as JPEG (`crates/anima-gateway/src/frames/picture.rs:33`), so text gains nothing. The frame code runs only on updates from the device, so this needs a timer path in `crates/anima-gateway/src/frames/`. The Low preset of RA-069 turns it off, because the PNG costs bytes on a relayed path. A hub with guacd is not changed. Today: `picture.rs` selects one format for an area and never sends it again. Source: warp-tech/warpgate@da7a82e `warpgate-web-desktop/src/dirty.rs:1-15` (Apache-2.0, port with the notice; JPEG first and PNG after 5 s still, with tiles of 64 px at line 15). Idea 10.
- **RA-069.** Approved as changed (R-NEW-sessionmetrics, OD-73). Quality presets. Each device has a quality preset: Low, Balanced, Sharp or Lossless. The preset is a field of the device in K1, under the ruling of RA-067 (CON-001), with its command and the MCP change tool of a device (`anima_device_update`), or a reason in Section 6 or 7 of [cli-mcp-plan.md](../plans/cli-mcp-plan.md) (CMD-030). For RDP the preset also sets the performance flags of Section 6.3.2 and a HiDPI switch; the hub sends none of those flags today (`crates/hub/src/fleet/sessions/tunnel/arguments.rs`, `fn rdp`), so this item builds them. The operator can change the preset during a session on Anima's gateway: that needs a new instruction from the client in the allow-list of K4 Section 4, under the same ruling. On a hub with guacd, a change applies to the next session, because guacd reads its flags and `force-lossless` only when a session starts. Today: JPEG quality 80, with no setting (`crates/anima-gateway/src/frames/picture.rs:7`). Source: apache/guacamole-server@bb1ba8e `src/libguac/display-worker.c:243-244` and `src/libguac/display-layer.c:113-118` (Apache-2.0, idea: a lossless switch for each layer). Idea 16.

The session view (OD-74):

- **RA-070.** Approved as changed (R-NEW-sessionview, OD-74). Notices in an open session. It is built first of RA-070 to RA-073, because MRDP-006 of [bundled-macos-rdp-plan.md](../plans/bundled-macos-rdp-plan.md) waits for it. The tab must show a notice, and keep the session open, for a state that a real source reports, and only for it. The host of MRDP-001 reports capture stopped, capture back, and Screen Recording or Accessibility missing; not Remote Desktop, because no API gives its state (R-NEW-macremotedesktop). The client reports "connection unstable" from the numbers of RA-067, and "paste refused", which is built (`apps/client/src/lib/sessions/view/remote/RemoteView.svelte:52,130`). "Screen locked" and "sign-in window" come only from the host of MRDP-001, or from the logon message of RDP if OD-79 approves RA-080; they are never guessed for a different server, and VNC has no signal for them. Not verified on a Mac: how the host sees the lock and the sign-in window. "Capture back" removes the notice "capture stopped". Each notice is a fixed text of the client; it never carries text from the host. The path of the state of the host, from the host through the desktop application and the hub to the tab, is a change of the contract and needs its ruling (CON-001). Under the same ruling, `SessionEndReason` gets one new reason for the end of MRDP-006, when the capture is not back within 10 s, and the notice "capture stopped" says that the session ends then; the other end reasons of RA-007 do not change. Today: apart from the notices of the clipboard, only the end of a session has a reason (`apps/client/src/lib/sessions/ending.ts`). Source: sqlpxc/airhand@a608bb3 `crates/airhand-proto/src/session.rs:323` and after (MIT, idea: notices in pairs of failed and recovered; its notice of a failed capture carries text from the host, which Anima does not show; it has no notice for a locked screen). Idea 9.
- **RA-071.** Approved as changed (R-NEW-sessionview, OD-74). Pointer and scroll. For each device, the client keeps a scroll speed, a reverse scroll switch, a pointer speed and a switch that swaps the buttons, on that computer or phone only; they are not a field of K1. The command line and MCP have no such setting, and Section 7 of [cli-mcp-plan.md](../plans/cli-mcp-plan.md) gives the reason (CMD-030). The scroll speed scales the step of 14 px for each notch of the phone wheel (RA-050). The pointer speed applies only to relative input, the phone trackpad of RA-050, because a browser sends absolute positions. The swap of the buttons applies to each input. The back and forward buttons are for RDP only and wait for their code: a guacamole-common-js with GUACAMOLE-2350, which is on the `main` branch of Apache only, not on `staging/1.6.1`, so the move of RA-066 does not bring it; on a local hub, Anima's gateway maps them to the extended mouse buttons of RDP (today it maps left, middle, right and the wheel, `crates/anima-gateway/src/rdp/pointer.rs:3-29`); on a hub with guacd, they wait for a release of guacd that has the commit `857c32b0` of 2026-11-03, which 1.6.0 does not have. The vendored guacamole-common-js knows five buttons (`apps/client/src/lib/sessions/tunnel/vendor/guacamole.js:9546-9582`). Source: m1k1o/neko@259d370 `client/core/src/overlay.ts:321-324` (Apache-2.0, copy with the notice: the scroll sensitivity and the reverse; it has no pointer speed and no swap). Idea 32.
- **RA-072.** Not approved (R-NEW-sessionview, OD-74, 2026-12-02). Drop to upload. It moves to Section 6.12 of [agent-tools-as-extensions.md](../proposals/agent-tools-as-extensions.md) (the remote file drop, AXT-090 to AXT-102, R-435) as a proposal to extend that drop to VNC and RDP sessions and to folders, and it is asked again with that section. The reasons: the file tunnel of K4 Section 9 ([contracts/tunnel.md](../../contracts/tunnel.md)) needs a live SSH session of the same operator and client address, which a VNC or RDP session is not, and the short-lived SSH session of AXT-093 is not approved; RA-038 is not built; and a second drop would be a second owner (PLN-016). Today: the SSH file panel takes the first file of a drop only (`apps/client/src/lib/sessions/files/FilesPanel.svelte:74`). Source: selkies-project/selkies@efa77f0 `web/selkies-web-core/lib/file-upload.ts:7-30` (MPL-2.0, idea only; the cited lines are a comment that describes an upload in slices with an offset and a `.part` file). Idea 40.
- **RA-073.** Approved as changed (R-NEW-sessionview, OD-74). A grid of sessions. The list of live sessions (RA-034) can show each session that is open in this client as a tile, view-only, with its state. It shows no tile for a session that is open in a different client, because that would need a second connection, and for RDP to Windows a second connection can disconnect the first user. A click on a tile opens its tab. A hidden tab and a tile get fewer frames each second: the client answers `sync` later, and both gateways pace on that answer (`crates/anima-gateway/src/frames/pacing.rs`), so the contract does not change; not tested at run time. The picture of a tile is only in memory; the hub stores none (RA-008). Today: hidden tabs stay mounted at the full frame rate (`apps/client/src/lib/sessions/view/remote/RemoteView.svelte:264`). Source: Apache Guacamole (Apache-2.0, idea: thumbnails of sessions; that it keeps them in its history is not verified, because guacamole-client is not cloned). Idea 37.
- **RA-074.** Approved as changed (R-NEW-ownclient, OD-75). Your own client. The device page must show the lines to connect with the operator's own programs: `ssh`, `scp`, and the RDP and VNC addresses, each with Copy. The lines are made from the host, the port and the user name that K1 already gives, with no new hub API and no new command (`anima device get` gives the same fields). A line holds no secret: no password and no key (SEC-005). Beside each line the page shows the fingerprint that Anima.ing pinned, the SSH host key (SEC-006) or the RDP certificate (D-5), and one line of text says that the operator's own program makes its own decision on trust. The lines say when they work: when the computer of the operator can reach the device, as on a hub on the VPN, where the client is on the same network (Section 4.1, as for WEB-004); on a hosted or link-only hub they say that the device cannot be reached directly. A button "Open in my RDP or VNC app" opens the device's own address, and only where the client can reach it; the build sets the form of the RDP link, and that a `vnc://` link opens Apple's own viewer is not verified (vault note "Ideas from Apple Screen Sharing"). For a device that the client cannot reach, the button opens the forward of AXT-084 of [agent-tools-as-extensions.md](../proposals/agent-tools-as-extensions.md) when AXT-079 to AXT-088 are approved (AX40) and built (AX42, AX46); that forward reaches only a loopback port of an enrolled device with SSH. Not verified: whether macOS Screen Sharing and Windows RDP accept a connection that comes to loopback. The page says that a connection through the operator's own program is not a session of Anima.ing and is not recorded (RA-008). Source: warp-tech/warpgate@da7a82e `warpgate-web/src/common/ConnectionInstructions.svelte:210-234` (Apache-2.0, idea: an SSH and an SCP command, the endpoint and the user name, each with Copy). Idea 36.

Wake and tests (OD-76):

- **RA-075.** Approved as changed (R-NEW-wakeandtests, OD-76). Wake-on-LAN from the daemon. The daemon must report the MAC address of each network interface of its computer, in a new field of its push (K8, [contracts/daemon-push.md](../../contracts/daemon-push.md)), which needs its ruling (CON-001); if the client shows where a MAC address came from, K1 changes under the same ruling. A MAC address stays out of each log (LOG-007). The hub fills the MAC address of RA-031 from it only when that field is empty, and it never overwrites a MAC address that the operator typed. It takes the wired interface that carries the default route, and it leaves out virtual, bridge, VPN and Docker interfaces and randomized addresses; when no address qualifies, the field stays empty. The site relay sends the packet to the broadcast address of each of its interfaces with fixed commands (D-4, CHK-012): the hub reads the interfaces of the relay (a read, MET-002), then runs `wakeonlan` once for each broadcast address, each with the limit of 10 s. This does not wait for the site daemon of VPN-006. Today: the operator types the MAC address; the daemon reports the name and the byte counts of each interface only (`crates/daemon-core/src/readings/reading.rs:37-41`); the relay runs `wakeonlan <mac>` once (`crates/hub/src/fleet/sessions/wake/relay.rs`). Source: Ylianst/MeshCentral@f606944 `meshuser.js:3106-3190` (Apache-2.0, idea: wake with the MAC addresses that the agent reported); the fan-out to the broadcast address of each interface from moonlight-stream/moonlight-qt `app/backend/nvcomputer.cpp:250-268` (GPL-3.0, idea only), and the sending from each local address of RustDesk `src/lan.rs:86-100` (AGPL-3.0, idea only). Not verified: on which interface Wake-on-LAN works on the operator's machines. Idea 31.
- **RA-076.** Approved as changed (R-NEW-wakeandtests, OD-76). Tests against real servers. It is built before RA-075. A CI job of its own, not the fast gate, must run the gateway against real xrdp, TigerVNC, x11vnc and wayvnc servers in containers, and a test on a slow link. The images of xrdp and TigerVNC come from Warpgate, and those of x11vnc, wayvnc and the security set-ups of TigerVNC from the compatibility lab of OpenScreens; the tests are written in Rust. The base images are pinned by digest and the versions of the packages are pinned, so that the job does not depend on the network or on a change of a package. The slow link is a proxy that the test runs, with no extra right in the container. The tests prove the built gateway now: the sign-in, the frames, the keys, the clipboard, the resize and the refusals of security; and whether a server keeps a key down after a connection closes (RA-061). They prove RA-061 and RA-068 when those are built, and RA-062 and RA-064 only if OD-70 approves them. Today: synthetic devices only (`crates/anima-gateway/tests`); no workflow runs a real server. R7 of [s2-rdp-tasks.md](../plans/one-click/s2-rdp-tasks.md) checked RDP only, by hand (xrdp 0.10.1 and the FreeRDP shadow server); TigerVNC and macOS Screen Sharing were checked by hand elsewhere, and x11vnc and wayvnc never. Source: warp-tech/warpgate@da7a82e `tests/images/rdp-server/` and `tests/images/vnc-server/` (Apache-2.0, copy with the notice; its RDP image calls itself a candidate that CI must still prove); burakgon/OpenScreens@0be57b6 `scripts/compat-lab/` (MIT, copy with the notice: TigerVNC in eight set-ups, x11vnc 0.9.17 and wayvnc 0.9.1; not in its own CI). Idea 24.

SSH sign-in (OD-77):

- **RA-077.** Approved as changed (R-NEW-sshcert, OD-77). A certificate for each SSH connection, as an option for each device. A stored key stays the default. When the option is on for a device, every SSH connection of the hub to that device uses a short-lived SSH user certificate that the hub signs for it: the sessions, the files tunnel (K4 Section 9), the connection test, the collector and the wake relay, so the device needs no stored key. The option comes first for one-click devices, because Anima.ing writes their own `sshd` configuration (`crates/remote-login/src/linux.sh:41-53`, `macos.sh:15-27`), which gets the lines that trust the hub's key (`TrustedUserCAKeys`) and its principals (`AuthorizedPrincipalsFile`). On a plain SSH device the option comes later, and the operator changes the system `sshd`; the hub and the daemon never do (MET-002). Each certificate opens one device only, as SEC-011 binds a stored key: it has one principal for that device, the `source-address` option for the address from which the connection of the hub arrives, and no extension for the forwarding of the agent, of a port or of X11. It is valid for at most 5 minutes, from 2 minutes before its signing, for the skew of a clock. The key ID is `anima:<operator>:<session>`, or `anima:hub:<job>` for a job of the hub, with `%` and `:` escaped, so the log of `sshd` names them; the page says that the name of the operator reaches the log of the device. This is for SSH access only; it is not an identity of an agent. Before the build, a security review is written in [security-findings.md](../security-findings.md): where the private key of the hub lives, how it is rotated, and how a device stops trusting a key that leaked (a list of revoked keys that the setup of Anima.ing writes). The certificate method of `SshAuth` and the read of the public key of the hub are new in K1, and the sentence of K4 Section 8.2 that SSH certificates are not used in Phase 1 changes ([contracts/tunnel.md](../../contracts/tunnel.md)); one ruling covers them (CON-001). The read of the public key gets its command and MCP read tool (CMD-030). The checks of a signed certificate (the key ID, the type of user, the same key, exactly one principal, no certificate that never expires) are ported from Warpgate as the hub's own tests. Today: `SshAuth` has `PASSWORD` and `PRIVATE_KEY` only (`contracts/schema.graphql:241-244`). Not verified: that the features of the hub build the Ed25519 signing of `ssh-key` (a release candidate), and that `sshd` logs the key ID on the operator's systems. Source: warp-tech/warpgate@da7a82e `warpgate-protocol-ssh/src/client/certificate.rs:16-110` (Apache-2.0, port with the notice; it makes a key for each try and asks Vault to sign it). Idea 29.

A desktop session across a drop (OD-78):

- **RA-078.** Not approved (R-NEW-desktophold, OD-78, 2026-12-02); corrected, and asked again when RA-054 and RA-060 are built and the count below is in. The count: the new VNC or RDP sessions of the same operator to the same device within 60 s of an end, by end reason, read from the session table (`crates/hub/migrations/0600_sessions_schema.sql`, which keeps the operator, the device, the protocol, the start, the end and the end reason), with no new code. Proposal: when the client of a VNC or RDP session on Anima's gateway drops, the gateway keeps the session to the device for 60 s. A drop is a close with no `disconnect` from the client; a `disconnect` is the operator's end (`crates/hub/src/fleet/sessions/tunnel/client.rs:40-43`) and is never held. Only the same operator can come back (RA-035), in that time, with a new ticket for the same session, and get the same session and a full picture; the gateway already keeps a copy of the screen (`crates/anima-gateway/src/screen.rs`). On a Mac host the hold is 30 s, the grace of MRDP-009, so the lock of the Mac is never later. A held session counts toward the limit of RA-036. The hold changes K4 Section 4 (the end after 15 s of silence of the client) and Section 5 (the end causes), RA-007 and RA-036; a ticket for a session that exists, from a new address, changes K1 as well as K4; one ruling covers them (CON-001). A hub with guacd is left out. The release of held keys when the input moves to a different client (RA-061) comes with it. A terminal session uses the holder of R-432 (THR-152), not this requirement. Source: warp-tech/warpgate@da7a82e `warpgate-web-clients-common/src/lib.rs:38-40,91-147,280-294` and `warpgate-web-desktop/src/api.rs:35-48` (Apache-2.0, port of the design with the notice: a grace of 60 s, a bounded replay that never sheds a structural message, a full picture on attach; its viewer has its own protocol, not Guacamole). Idea 27.

RDP options (OD-79):

- **RA-079.** Not approved (OD-79). An RDP device can open on its own sign-in screen with Network Level Authentication, and with no password sent through CredSSP. Source: an IronRDP patch in warp-tech/warpgate@da7a82e (Apache-2.0 and MIT, port; vault idea warp-tech-warpgate-03).
- **RA-080.** Not approved (OD-79). When an RDP device sends its Save Session Info message, the audit log must record "signed in on the device", with the time and no content (RA-008). Source: warp-tech/warpgate@da7a82e (Apache-2.0, port; vault idea warp-tech-warpgate-05).
- **RA-081.** Not approved (OD-79). The operator can turn on the RDP graphics pipeline (EGFX) for a device, for GNOME Remote Desktop and KRDP. Today it is off (`crates/anima-gateway/src/rdp/opening.rs:209`). Source: warp-tech/warpgate@da7a82e (Apache-2.0, port; vault idea warp-tech-warpgate-01).
- **RA-082.** Not approved (OD-79). An RDP session can send the layout of the client's screens to the device, so that the device shows more than one monitor. Today: no monitor layout is sent (`crates/anima-gateway/src/rdp/opening.rs:164`). Source: the table stakes of the note (six tools).

VNC sign-in and the protocol of Apple (OD-80):

- **RA-083.** Not approved (OD-80). The gateway must offer the RSA-AES sign-in of VNC (security types RA2 and RA2ne). It must keep the SHA-256 of the server key at the first connection and compare it each time after, as SEC-006 does for SSH. Raspberry Pi OS, RealVNC and wayvnc use it by default. Today: Apple (30), VNC password (2) and none (1) only. Source: burakgon/OpenScreens@0be57b6 (MIT, port; vault idea openscreens-06).
- **RA-084.** Not approved (OD-80). For a Mac device, the gateway can use the encrypted handshake of Apple's Screen Sharing and its High Performance mode: a private virtual display at the size of the viewer, display privacy, HEVC and sound. Effort L. Source: burakgon/OpenScreens@0be57b6 (MIT, idea; vault idea openscreens-10); the documents of Screens (vault idea screens-edovia-03). Not tested.

Consent on the device (OD-81):

- **RA-085.** Not approved (OD-81). The operator can set a device so that each new session needs a yes on a signed-in phone. The hub must check it on each path that opens a session to the device: the client, the command line and an MCP tool. Source: the documents of TeamViewer (idea; vault idea teamviewer-03).
- **RA-086.** Not approved (OD-81). A "Not shared" switch on the device. When a person at the device turns it on, the daemon or the host of MRDP-001 refuses each new session until a person turns it off there. The hub cannot change it. Source: the documents of NoMachine (idea; vault idea nomachine-03).
- **RA-087.** Not approved (OD-81). The hub can send a notification when a session to a device starts or ends. It names the device, the kind of session, and if a person, the command line or an agent holds it. Source: the documents of Splashtop (idea; vault idea splashtop-02).

### 6.4 Uptime checks

| Check type | Test | Settings |
| --- | --- | --- |
| ICMP | Send a ping to the host | Timeout, IP version (4 or 6) |
| TCP | Open a TCP connection to a port | Port, timeout |
| TLS | Open a TLS connection to a port and examine the certificate | Port, server name, timeout |
| HTTP(S) | Send a request to a URL | URL, method, headers, body, maximum redirects, accepted status code ranges, keyword, JSON query with expected value, authentication (basic, bearer), TLS certificate check |
| DNS | Resolve a name | Name, record type, resolver, expected value |
| Push | The device sends a request to a token URL on the hub. If no request comes in the interval, the check is Down. | Interval, token |
| Group | The status of the group is the worst status of its child checks | Child checks |

Phase 2 adds these check types: Docker container, SNMP, Tailscale ping and systemd service (through SSH). Phase 3 adds domain expiry (through RDAP).

Each check has these common settings:

| Setting | Default |
| --- | --- |
| Interval | 60 seconds |
| Retries before Down | 3 |
| Retry interval | 20 seconds |
| Response time limit for Degraded | 1000 milliseconds |

- **CHK-001.** The hub must run each check at its interval.
- **CHK-002.** The hub must set the check to Down only after the number of failed retries is equal to the "Retries before Down" setting.
- **CHK-003.** The hub must record each heartbeat with the time, the status, the response time and an error message.
- **CHK-004.** The status of a device is the worst status of its checks.
- **CHK-005.** The operator must be able to pause a check.
- **CHK-006.** The operator must be able to put a device in maintenance. Anima must not show a Down status for a device in maintenance.
- **CHK-007.** For an HTTPS check, the hub must show the number of days until the TLS certificate expires.
- **CHK-008.** Each check must have an "Invert" setting. When it is on, a failed test gives the status Up. Example: a port that must be closed.
- **CHK-009.** Each check type must have a fixed identifier in the database, for example `tcp` or `tls`. Do not change the meaning of an identifier in a later version. Add a new identifier for new behaviour.
- **CHK-010.** The hub must have a watchdog for the check scheduler. If checks are late by more than 2 intervals, the hub must write an event log entry with the severity Error.
- **CHK-011.** The hub must calculate uptime from aggregate tables (DB-008). Do not read all raw heartbeats to calculate uptime.
- **CHK-012.** The hub must not start a shell command with text that the operator supplied.
- **CHK-013.** An ICMP check that has never been Up must repair its method (R-064): when it is Down, has used its retries and the operator has not edited it, the hub must try a TCP connect to the device's connection ports (SSH first). If one answers, the hub must change the check to TCP on that port and write an event and an audit entry. The hub must never change a check that was ever Up or that the operator edited.
- **CHK-014.** Restart loops. A systemd service check and a Docker container check have the setting "Detect restart loops". It is on for a new check and off for a check made before it existed (CHK-009). When it is on, the check also reads the restart count of the unit or the container. Three restarts or more in 15 minutes make the check Degraded with the reason "Restart loop". The check leaves this state after 30 minutes with no restart. (R-115)
- **CHK-025.** Approved (R-NEW-critical, OD-54). The operator can mark a check as Critical. A Down of a critical check goes to the channels that the operator chose for critical alerts, at the highest priority of each channel (5 for ntfy), and the push shows the text of what to do. That text is NOT-020 of the monitoring sweep. On the Anima.ing relay, MOB-070 of [mobile-plan.md](../plans/mobile-plan.md) still applies: the text goes in the sealed part, as the body of a check alert does (R-NEW-critical). Source: fleetdm/fleet@99425786d `server/fleet/policies.go:22-27,396-402` (MIT; Fleet keeps Critical in its paid edition, so take the idea). All-in-one sweep, idea 34. Today the ntfy priority is one value for each channel.
- **CHK-026.** Approved (R-NEW-signinalerts, OD-55). Sign-ins on a device. The daemon must read the users that are signed in and the SSH sign-ins from the logs of the system, and send only the user, the source address, the time and the result, never a line of a log (LOG-007). The operator can list the expected addresses, for example the VPN range (NET-001). A sign-in from a different address is a problem on the "Needs attention" list (DEV-026) with a notification. Source: everwas/everwas@2b05785 `agent/internal/inventory/logins.go:12-50` (AGPL-3.0, "or later" not checked: check before a port); 1Panel-dev/1Panel@f179365b8 `agent/app/service/alert_helper.go:517-588` (GPL-3.0, idea). A bet of the all-in-one sweep (everwas-10, 1panel-04). Everwas reads only the current sessions, from utmp, and reports a source that it cannot read as an error, not as an empty list (`logins.go:44-55`); 1Panel reads the SSH logs and adds loopback and the machine's own addresses to the expected list (`alert_helper.go:575-588`). The system daemon has an empty capability set and `ProtectSystem=strict` (`crates/daemon/units/anima-daemon.system.unit`): it can read utmp, but on common distributions not the SSH sign-ins without a group such as `adm` or `systemd-journal`. The task names the read access for each supported system and changes the unit in the same commit (R-NEW-signinalerts); not checked for each distribution or for macOS.

CHK-015 to CHK-024 come from the monitoring sweep of 2026-11-28 (vault note "Ideas from Monitoring"). Section 11 holds the decision for each group. CHK-015 and CHK-020 are approved (R-NEW-flapgate, OD-29), CHK-016 (R-NEW-outagerecord, OD-30), CHK-017 (R-NEW-pushsignals, OD-31) and CHK-021 to CHK-024 (R-NEW-checktools, OD-32); CHK-018 is not taken. The source of each gives the path, the commit and the licence. "Copy with the notice" is the class that the sweep gave to code under MIT, Apache-2.0, BSD-3-Clause or WTFPL: a copy keeps the notice of the licence. "Idea only": write new code from the design. These classes are not legal advice. CHK-019 is not used, because old merge messages give it for INT-001 ([deferred.md](../deferred.md)).

- **CHK-015.** Flap control. Approved (R-NEW-flapgate, OD-29). Each check has the setting "Successes before Up". It is 2 for a new check and 1 for a check made before it existed (CHK-009). A Down check becomes Up only after that number of successes in a row. When a check changes status 5 times or more in 300 seconds, the hub marks it "Flapping". It then sends one notification of the kind Flapping and holds the other notifications of the check. The check leaves Flapping after 15 minutes with no change of status, and the hub sends the current status once. Today a first success makes the check Up (`crates/hub/src/fleet/checks/evaluation.rs:76-94`). (Sweep idea 3. Sources: Gatus `alerting/alert/alert.go:35-39,76-82` and `watchdog/alerting.go:83-118` at `TwiN/gatus@d3d15d0`, Apache-2.0, copy with the notice; Pulse `internal/alerts/notification_policy.go:86-170` and `default_config.go:209-211` at `rcourtman/Pulse@e6d4b3a`, MIT, copy with the notice.)
- **CHK-016.** Outage record. Approved (R-NEW-outagerecord, OD-30). The hub must open an outage when a check goes Down and close it when the check goes Up. An outage keeps its start, its end, the check, the device, the first error message and each notification sent for it. The operator can acknowledge an open outage. The outage then records the actor (LOG-012 to LOG-020) and the time, and the hub sends no resend (NOT-005) for it. The operator can add a note to an outage. The Checks tab shows the outages of the last 90 days as a timeline. The command line and the MCP server read outages (CMD-030). An outage is not an incident of a status page (OBS-015 of [extensions-plan.md](../plans/extensions-plan.md)): the hub never publishes an outage. (Sweep idea 7. Sources: Pulse `internal/alerts/ack_state.go:1-69` (the map of acknowledged alerts; the acknowledge with the user and the time is `internal/alerts/manager.go:235-240`) and `internal/ai/memory/incidents.go:20-60` at `rcourtman/Pulse@e6d4b3a`, MIT, copy with the notice; OpenStatus `packages/services/src/monitor-incident/acknowledge.ts:16-56` at `openstatusHQ/openstatus@31b8381`, AGPL-3.0 with no "or later" grant, idea only.)
- **CHK-017.** Push signals. Approved (R-NEW-pushsignals, OD-31; with three details added). The push URL of a check (`/push/{token}`) must also accept the paths `/start`, `/fail`, `/log` and `/{code}`, with an exit code from 0 to 255, and the query `rid`, a run identifier. `/start` starts a run: if no finish comes in the interval after it, the check goes Down. An exit code above 0 and `/fail` are a failure. `/log` records a message and does not change the status. A finish with the `rid` of a start records the time of the run. The token rules of LOG-007 do not change. Three details: (1) The route accepts a body longer than its limit of today, keeps its first 10,000 bytes as the message of the run, with the heartbeat (DB-009), and drops the rest; it does not refuse the push. (2) A run that `/start` began and that does not finish in time is Down at once, without the retries of CHK-002. (3) `rid` must be a UUID; the route refuses another form. Today the route refuses a body over 1,024 bytes (`crates/hub/src/fleet/checks/push.rs:37,250-255`), and a missed push is a failed attempt to which the retries apply (`crates/hub/src/fleet/checks/scheduler/schedule.rs:110-111`). The aim is that a wrapper made for Healthchecks works with a new base URL; no wrapper was tested. Today the route takes only `status`, `msg` and `ping` (`crates/hub/src/fleet/checks/push.rs`). (Sweep ideas 14 and 15. Source: Healthchecks `hc/api/urls.py:33-39`, `hc/api/views.py` and `hc/api/models.py:300-378,501-562` at `healthchecks/healthchecks@c1039ad`, BSD-3-Clause, copy with the notice; the three details are those of Healthchecks: the first 10,000 bytes of a body (`hc/api/views.py:228`, `hc/settings.py:273`), a started run that is down when its time passes (`hc/api/models.py:359-361`) and a UUID for `rid` (`hc/api/views.py:249-252`).)
- **CHK-018.** Push key and job name. Not approved: R-NEW-pushsignals (OD-31) did not take it, and it needs a review of LOG-007, SEC-002 and the token rules, then a new decision. Each device can have one push key. The URL `/push/{key}/{name}` is the push check with that name on that device. With `?create=1`, the first ping makes the check, up to 50 push checks on one device. One secret then opens many checks, so LOG-007 and the token rules need a new review. (Sweep idea 15. Source: Healthchecks `hc/api/urls.py:77-78` and `hc/api/views.py:275-296` at `healthchecks/healthchecks@c1039ad`, BSD-3-Clause, copy with the notice.)
- **CHK-020.** Connectivity gate. Approved (R-NEW-flapgate, OD-29; reworded). When a check of a public address or of an address of the VPN fails with a transport error (no connection, no name, a time-out), the hub must test its own way out. It sends an HTTPS request to the 2 public addresses of a setting. If no address answers, the hub keeps the heartbeat with the status Unknown and the reason "The hub has no network". The check then does not change status, its count of failures does not go up and does not go back to 0, and it sends no notification. A check of a private, loopback or link-local address keeps its own result, because the hub reaches it without its way out. While the hub has no network, a missed push does not make a push check Down. The hub refuses a private, loopback or link-local address for the setting. Today a result that the hub could not judge sets the check to Unknown and its count of failures to 0 (`crates/hub/src/fleet/checks/evaluation.rs:67-73`), so the gate needs a path of its own. (Sweep idea 21, which limits the gate to public targets. Sources: Gatus `config/connectivity/connectivity.go:16-54` at `TwiN/gatus@d3d15d0`, Apache-2.0, copy with the notice: one TCP target on port 53, tested before each run; when it fails, Gatus skips the run, the deadlines of push checks included (`watchdog/external_endpoint.go:37-40`), and stores nothing. Checkmate `server/src/worker/worker.pipeline.ts:134-151` and `server/src/domain/egress/egress.service.ts:135-212` at `bluewave-labs/Checkmate@e6a5b97`, AGPL-3.0, idea only ("or later" grant not settled): it tests its way out only after a transport failure, with 2 HTTPS targets, and keeps the result out of the status. The Unknown status and the limit to public and VPN addresses are the design of Anima.ing.)
- **CHK-021.** Test a check once. Approved (R-NEW-checktools, OD-32). The check form must have "Test now". The hub runs the test of the values in the form once, with the address policy of the check type, and returns the status, the response time and the error. It stores nothing: no check, no heartbeat and no event. The operator can ask for up to 5 runs, and the result then gives the median and the 95th percentile. The command line and the MCP server give the same function (CMD-030); its MCP tool `anima_check_test` is a change tool, `allow` by default, and the function of the hub is a mutation, so a key of the `read` scope cannot run it (R-NEW-checktesttool, OD-MR2 of [cli-mcp-plan.md](../plans/cli-mcp-plan.md)). The pattern is `testConnection` (DEV-013). (Sweep idea 20. Sources: Kener `src/routes/(manage)/manage/app/monitors/[tag]/components/MonitorTypeCard.svelte:339-361` at `rajnandan1/kener@fee2051`, MIT, for the dialog; OpenStatus `apps/server/src/routes/v1/check/http/post.ts:56-204` at `openstatusHQ/openstatus@31b8381`, AGPL-3.0, idea only, for the repeats. Both tools store a row; "stores nothing" is the rule of Anima.)
- **CHK-022.** Copy a check. Approved (R-NEW-checktools, OD-32). The operator can copy a check to the same device or to a different device. The copy has the settings, the tags and the channels of the check and the name "<name> (copy)". It has a new push token and no history. The audit log records the copy as a new check. (Sweep idea 35. Source: Healthchecks `hc/front/views.py:1086-1126` at `healthchecks/healthchecks@c1039ad`, BSD-3-Clause, copy with the notice. A copy to a different device is the design of Anima.)
- **CHK-023.** All checks. Approved (R-NEW-checktools, OD-32). The client must have a page with the checks of all devices, with search and with filters for status, paused and tag. The filters are in the address of the page. The operator can select checks and pause, resume or delete them together. A delete asks for confirmation. The command line has the same list and actions (CMD-030). Today the checks show only on the page of each device (`apps/client/src/routes/devices/[id]/checks/`). (Sweep idea 28. Sources: Peekaping `apps/web/src/app/monitors/page.tsx:54-95` at `0xfurai/peekaping@93e8c86`, MIT, for the filters in the address; Uptime Kuma `src/components/MonitorList.vue:140-144,597` at `louislam/uptime-kuma@ddbf686`, MIT, for the actions together. Copy with the notice.)
- **CHK-024.** Checks as a document. Approved (R-NEW-checktools, OD-32). The command line can export the checks, the maintenance windows and the channel choices of a hub as one document with a version. It can apply a document after a dry run that lists each change. The document holds no secret (MCP-004): it names a channel and does not hold its address. It overlaps the export of S10 of [one-click-plan.md](../plans/one-click/one-click-plan.md). (Sweep idea 39. Source: Peekaping `apps/server/internal/modules/workspaceport/document.go:1-25` and `report.go:9-40` at `0xfurai/peekaping@93e8c86`, MIT. Peekaping keeps secrets in the document and has no dry run; neither part is copied.)

### 6.5 Maintenance windows

A maintenance window is a period when Anima does not show a Down status and does not send notifications.

| Window type | Example |
| --- | --- |
| Manual | The operator starts and stops the window. |
| Single | 2026-11-20 from 22:00 to 23:30 |
| Recurring, interval | Every 14 days, for 2 hours |
| Recurring, weekday | Every Sunday from 03:00 to 04:00 |
| Recurring, day of month | The 1st day and the last day of each month |

- **MW-001.** Each window must have a time zone.
- **MW-002.** A window can continue past midnight.
- **MW-003.** The operator must be able to apply a window to one or more devices, checks or tags.
- **MW-004.** The hub must keep a window as a rule with fields. Do not keep a window as a raw cron text.
- **MW-005.** Monitoring mode. Approved (R-NEW-devicealerts, OD-28; monitoring sweep of 2026-11-28, as CHK-015 says). Each device has a mode: Normal, Expected offline, Muted or Retired. A window ends at a time; a mode stays until the operator changes it. Expected offline sends no device-offline notification (NOT-010) and shows the device as Offline, not as a problem. Muted shows each status and sends no notification for the device. Retired keeps the history, stops the checks and the metrics collection of the device, and hides the device behind a filter. The audit log records each change of mode. R-115 put "muting alerts for a set time" in its later list; this mode is the form with no end time. (Sweep idea 23. Source: Pulse `internal/unifiedresources/resource_operator_state.go:15-75` and `internal/alerts/intent_policy.go:24-45` at `rcourtman/Pulse@e6d4b3a`, MIT, copy with the notice.)

### 6.6 Resource metrics

The hub collects these metrics from each device that has a metrics source:

| Metric | Unit |
| --- | --- |
| CPU usage | Percent |
| Memory usage | Percent and bytes |
| Disk usage for each mounted file system, shown by drive (MET-026) | Percent and bytes |
| Drives of the device, Linux: name, kind (NVMe, SSD, HDD), size and mounts (MET-027) | Inventory |
| Activity of each drive, Linux: read, write and busy (MET-028) | Bytes per second and percent |
| Network traffic, in and out | Bytes per second |
| System uptime | Seconds |
| Load average (Linux and macOS) | Number |
| GPU usage, for each GPU | Percent |
| Video memory (VRAM) usage, for each GPU | Percent and bytes |
| GPU temperature and power, for each GPU | Degrees Celsius and watts |

Metrics sources, in order of preference (R-084):

- **Anima daemon (push).** A small headless program, `anima-daemon`, runs on the device. It reads the values on the device and pushes them to the hub over the VPN. Use the daemon on each macOS and Linux device that can run software.
- **SSH (daemonless).** This is the fallback for devices that cannot run software, for example routers and NAS appliances. The hub connects with SSH and reads system values. On Linux, the hub reads `/proc`. On macOS, the hub uses `vm_stat`, `sysctl` and `df`.

The daemon and the SSH collector parse the same command output and files with the same code (MET-016).

GPU metrics sources (daemon, or SSH as the fallback):

| GPU type | Command or file | Notes |
| --- | --- | --- |
| NVIDIA | `nvidia-smi --query-gpu=index,name,utilization.gpu,memory.used,memory.total,temperature.gpu,power.draw --format=csv,noheader,nounits` | The NVIDIA driver must be installed on the device. |
| AMD | `/sys/class/drm/card*/device/gpu_busy_percent`, `mem_info_vram_used`, `mem_info_vram_total` | The `amdgpu` driver supplies these files. |
| Intel | `intel_gpu_top -J` | Integrated GPUs share system memory. Show GPU usage only. |
| Apple silicon (macOS) | Daemon: IOKit `IOAccelerator` performance statistics (Device Utilization %, In use system memory, `gpu-core-count`); IOReport for GPU power where macOS gives it. SSH: `ioreg -r -d 1 -c IOAccelerator` (GPU usage only). | The GPU shares system memory (unified memory). Do not show a VRAM value (MET-007). Memory usage includes the GPU. The daemon shows GPU usage and the GPU's share of memory in use as a number, not as a VRAM bar. |

The daemon may read NVIDIA values through NVML in place of `nvidia-smi`. The values must be the same.

- **MET-001.** The SSH collector must collect metrics every 30 seconds. The daemon rules are MET-014 and MET-015. (R-084)
- **MET-002.** The SSH collector and the daemon must only read values on the device. Neither must change the device. The daemon may write only its own configuration, token and buffer files. One exception: a second unit of the daemon, which has no network access, may replace the program files of the daemon with a verified release and keep the previous version (ROL-015 to ROL-017). One more exception: the daemon does the model work of the fixed list of CAG-003, and with it changes only its own folders (CAG-009). One more exception: while a thread that the daemon runs is Starting or Working, the daemon may stop idle sleep of its computer, with a hold that ends with the daemon process and changes no sleep setting (AWK-009 to AWK-012). (R-084, R-139, R-344, R-NEW-agentawake)
- **MET-003.** The device detail view must show a chart for each metric for 1 hour, 24 hours and 7 days.
- **MET-004.** The device card must show a metric in `--status-degraded` colour when the value is more than 85 percent.
- **MET-005.** WIN2 adds native Windows daemon metrics for CPU, memory, uptime, mounted disks and network interfaces (operator, 2026-11-20). Windows SSH and WinRM metric collection remain out of scope. Readers must leave unsupported values absent, as MET-007 requires for a missing GPU. A device left at Other is first detected (DEV-025).
- **MET-006.** The hub must find the GPUs of a device at the first metric collection. The hub must find them again each 24 hours and after a device restart.
- **MET-007.** If a device has no GPU with its own memory, the client must not show VRAM. Do not show "0 %" for a missing GPU.
- **MET-008.** If a device has a GPU with its own memory, the device card must show a VRAM bar after the disk bar. If the device has more than one GPU, the bar must show the GPU with the highest VRAM usage.
- **MET-009.** The device detail view must show a chart for GPU usage and VRAM usage for each GPU. The chart label must include the GPU index and name.
- **MET-010.** Withdrawn with the Proxmox VE integration (R-109). A GPU passed through to a virtual machine is read by the daemon in that virtual machine.
- **MET-011.** A device's metrics source must be one of `daemon`, `ssh` or `none`. When a device has a working daemon, the hub must stop SSH metric collection for it. If the daemon is removed or its token is revoked, the operator can switch the device back to `ssh`. (R-084)
- **MET-012.** Enrolment. The operator makes an enrolment code for one device on the Device page ("Install daemon"). The code must be 128 random bits, expire after 15 minutes and work only once. A second use must fail, even when the first use failed later in the exchange. The hub must keep only its SHA-256. `anima-daemon enrol <code>` swaps the code for the device's daemon token. Only a signed-in operator can make a code. (R-084)
- **MET-013.** Daemon token. The format is `anima_daemon_` and 43 base64url characters. The hub must keep only its SHA-256. A token is bound to one device. It allows only two calls: push readings for that device, and renew itself. It must not call the GraphQL API, open a session or read anything. It expires after 365 days. The daemon renews it during the last 30 days with the current token; the old token stops working when the new one is first used. The operator can revoke it on the Device page; revocation takes effect on the next push. The daemon keeps it in the macOS Keychain, or on Linux in a file with mode `0600` owned by the user that runs the daemon. No log, event, metric or error message must contain a token or an enrolment code (LOG-007). (R-084)
- **MET-014.** Sampling and push. The daemon samples every 2 seconds. Each 10 seconds, it makes one point from the samples: the mean, and also the maximum for CPU and GPU usage. It pushes the new points every 10 seconds in one batch. While the hub cannot be reached, it keeps the points as MET-022 says and sends them when the hub comes back. (R-084, R-115)
- **MET-015.** The hub must store daemon points at 10-second resolution. The aggregates and retention (D-25) apply to every source. (R-084)
- **MET-016.** The parsers for `/proc`, `vm_stat`, `sysctl`, `df`, `lsblk`, `nvidia-smi`, `amdgpu` sysfs, `intel_gpu_top -J` and `ioreg` must be pure functions in `daemon-core`. The hub's SSH collector and the daemon must both call them. (R-084)
- **MET-017.** The hub must refuse a batch, and write the refusal to the event log without the token, if the token is unknown, expired or revoked; if the batch names a device other than the token's device; if a point is more than 24 hours old (MET-022) or more than 60 seconds in the future; or if the batch is larger than 512 KiB. The ingest endpoint must follow NET-002 and NET-003. (R-084)
- **MET-018.** If the hub gets no batch from a daemon for 3 push intervals (30 seconds), the hub must mark the device "metrics stale". The device card and the detail view must show the last values in the muted colour with the label "Stale". The hub must write one event when a device becomes stale and one when it recovers. A stale daemon is not a Down check. (R-084)
- **MET-019.** The Device page must show "Install daemon" with the install command and a fresh enrolment code. The desktop app can install the daemon on the computer it runs on: the Tauri shell copies the binary and writes the LaunchAgent or systemd unit, and the client's `lib/metrics/` holds the logic. On Linux, the daemon runs as a systemd user or system unit, and its log goes to the journal. On macOS, it runs as a LaunchAgent, and it writes its log to `~/Library/Logs/Anima/anima-daemon.log`, rotated at 1 MiB with one older file. (R-084, R-312: made overnight, not yet confirmed)
- **MET-020.** The daemon must connect only to the hub, with HTTPS to `hub.anima.ing` on tcp 443 at the hub's VPN address. The daemon must not listen on any port in Phase 3. The VPN policy must allow daemon devices to reach only that port of the hub (VPS-005 for each live change). In the link mode of the hub, the daemon must connect only to the Unix socket that `anima-link` makes for it on its own computer, a socket that only the user of the daemon can open; the link authenticates the hub by its key. The daemon must send no request to a TCP port of its own computer, and it must refuse `http` for every host. One exception for the model work of contract K11 (`contracts/compute/model-work.md` Section 4): a child fetch process and a child probe process of the daemon, made from the same program file in a fixed mode, with no daemon token, no hub origin and no proxy, may connect as follows. The fetch process connects with HTTPS only to the fixed Hugging Face hosts of the daemon program and to the release source of a runtime in the daemon configuration, and follows a redirect only to a host of the fixed list, never to `http` or an IP address, at most 5 times. The probe process sends requests only to `http://127.0.0.1:<port>` of a model server that the daemon started, after it confirms that the listener belongs to that server. The part of the daemon that speaks to the hub makes no other connection. (R-084; operator, 2026-11-15; R-172, 2026-11-18: the socket in place of the local port; R-344: the exception of the model work; SEC-C-012: the exception of R-336 for task L1-6 removed, SF-364)
- **MET-021.** Disk forecast. The hub must forecast when each disk of a device will be full, from the used bytes of the disk (not from the percent). It takes the median of each hour of the last 7 days. It makes no forecast with fewer than 12 hourly medians, with less than 24 hours from the first to the last, or when the newest median is older than 2 hours. It fits a line to the whole window and a line to its recent half (at least 8 hourly medians). It makes a forecast only when both lines rise faster than a minimum rate in bytes (proposed: 0.1% of the size of the disk each day) and the confidence is at least 0.80: the R² of the line of the whole window, times the smaller of 1 and the span of the data divided by 48 hours, times the agreement of the two lines. A forecast that cannot be made (too little data, old data, a low confidence) is unknown, not a recovery: it ends no notification of NOT-008 and starts no threshold again. When the forecast is inside 30 days, the device detail view must show it beside the disk value, for example "Full in about 9 days". The forecast is one pure function in the hub. Source: Pulse (MIT), `internal/alerts/capacity_forecast.go@e6d4b3a:15-26,61-154,259-269`; port, with the notice kept, with bytes for the percent of Pulse. Not verified: how the hub gets the size of a mount and how a resize shows in it. (R-115; changed by R-NEW-diskforecast, OD-40. The first form fitted a straight line to the used bytes of the last 24 hours, with no forecast under 1 hour of data or when the use did not grow.)
- **MET-022.** Daemon buffer. The daemon must keep unsent points in its buffer file (MET-002), so a restart of the daemon keeps them. The buffer holds up to 24 hours of points, and the oldest are dropped first. Before it sends points older than 1 hour, the daemon must reduce them to one point for each 60 seconds. The hub must store such a point once, at its own time, in the 10-second table and the aggregates (MET-015). (R-115)
- **MET-023.** `anima-daemon doctor` must check the configuration, the token file, the hub address, a TLS connection to the hub on tcp 443, and the readers that the device has. It must print one line for each check, with "ok" or the problem and the next step. It must exit with code 1 when a check fails. It must not print the token (LOG-007) and must not change anything (MET-002). (R-115)
- **MET-024.** After the Device page shows the install command (MET-019), it must wait for the first batch from that device. It shows "Waiting for the first readings…", and then "Connected" with the number of disks and GPUs found. It must use the metrics subscription and must not poll. If the enrolment code expires first, it shows "Make a new code". (R-115)
- **MET-025.** A metric chart must join a gap of up to 2 missing points. A longer gap, and a stale period (MET-018), must show as a break in the line. The chart must label its highest value with its time, for example "Peak 92 % at 14:05". A device with fewer than 2 points must show "Collecting data" in place of the chart. (R-115)
- **MET-026.** Storage is shown drive by drive, never as one combined total: a full root disk must not hide behind an empty large drive, and a slow drive is a different resource from a fast one. (Operator ruling in chat, 2026-11-12)
- **MET-027.** Drives (Linux). With each collection, the SSH collector and the daemon must read `lsblk -J -b -o NAME,TYPE,SIZE,ROTA,TRAN,MOUNTPOINTS`, and the same with `MOUNTPOINT` when the device's util-linux (older than 2.37) refuses `MOUNTPOINTS`. A drive is a top-level device of type `disk` with a size above zero; `loop`, `ram` and `zram` devices are not drives. The kind is NVMe for transport `nvme`, else SSD when not rotational (ROTA 0), HDD when rotational (ROTA 1), and Disk otherwise; the operator never enters it. A mount belongs to the drive under it through partitions, encryption (`crypt`) and LVM, so `/` on an LVM volume in a LUKS container on `nvme1n1p3` belongs to `nvme1n1`. Swap and the mounts the disk series leave out (pseudo file systems, system images, `/recovery`, running AppImages; D-5) are not listed. At most 32 drives and 32 mounts per drive are kept; names and mount points follow the series label rule (K8 Section 4). The hub keeps each device's drives (`metrics.drives`) and replaces them when they change; an output that cannot be read leaves them as they are. (Operator ruling in chat, 2026-11-12)
- **MET-028.** Drive activity (Linux). The SSH collector and the daemon must read `/proc/diskstats` with each collection and store, for each drive of MET-027, the read and the write bytes per second (sectors of 512 bytes) and the busy percent (the time the drive spent on I/O over the time between the two readings). Like the network rates, there is no value without an earlier reading, for a drive new since it, or for a counter that went back. The device detail view charts the read and write rates of each drive (MET-003). (Operator ruling in chat, 2026-11-12)
- **MET-029.** The Overview tab must show a Storage section after Metrics. On top, one summary line as text, not a bar: the number of drives, their total size and how many are not mounted ("4 drives · 31.0 TiB · 1 not mounted"). Then one row per drive: its name, its mount points in the monospace font, its kind as text (NVMe, SSD, HDD, Disk; never colour alone), its size, a used bar for each mount with the value as text ("7.3 TiB · 41 %"), and its read, write and busy values. A drive with no mount shows its size and "Not mounted" in the muted colour, with no bar. A mount that belongs to no drive the hub knows (a network file system, or any mount on macOS) is a row of its own. Loading, empty and failed states follow the Metrics section. (Operator ruling in chat, 2026-11-12)
- **MET-030.** The device card's disk bar shows the fullest mount (MET-004) and is labelled with that mount ("Disk /", "Disk /mnt/archive"). When the device has more drives than the one that holds that mount, the bar shows "+N drives", unmounted drives counted. (Operator ruling in chat, 2026-11-12)
- **MET-032.** Battery (R-303; the power state of CAP-004 of [compute-plan.md](../plans/compute-plan.md)). A device that runs on a battery (a laptop, a phone, a tablet) must report, for each battery that powers it, its charge in percent and its state: charging, discharging, full, on mains and not charged, or unknown; when it is cheap to read, also the time to empty or to full and the health (the capacity when full against the capacity of its design). A battery of a connected device (a mouse, a keyboard) is not one. The daemon reads Linux from `/sys/class/power_supply` and macOS from its power sources; the app of a phone or a tablet reads its own. The hub keeps the charge as a series and the last state. Each client shows the charge beside the processor, the memory and the disk where it shows them (the Devices list and its grid, the Overview of a device, the device rows of Agent usage), in one compact form of the same height as those meters, with a mark for charging that is not colour alone, and a quiet warning at 20 % and at 10 % while it discharges. A device with no battery shows nothing. The hub gives the battery in the query of the device, `anima device show` prints it, and the MCP tool of the device gives it (CMD-030).
- **MET-031.** macOS has no `lsblk`: the hub knows no drives of a macOS device, so its Storage section lists its mounts (the data volume) as MET-029's rows of their own, with no kind and no activity, and its card shows no "+N drives". Windows daemon devices likewise show their mounted disks; Windows SSH metrics remain unavailable (MET-005, WIN2). (Operator ruling in chat, 2026-11-12)
- **MET-045.** Proposed; not approved (OD-56). Watch only. A setting at the machine, in a file of the daemon that only an administrator of the machine can change, puts the daemon in "Watch only". The daemon then refuses each item of work, each update and each change from the hub, and says so in each push. The hub cannot clear it, and the client shows "Watch only" on the device. ROL-028 and HOST-027 are two cases of this rule. Source: tyxak/remotepower@f08333b `client/remotepower-agent.py:158-200` and `docs/agent-commands.md:49-75` (MIT, port); the locks at install of nezhahq/agent@317ad80 `model/config.go:29-46` (the licence of the agent was not checked: idea). A bet of the all-in-one sweep (remotepower-02, nezha-04).
- **MET-046.** Proposed; not approved (OD-56). The daemon must report the SSH host key fingerprints of its machine at enrolment and when they change. At the first SSH session the hub compares the key of the device with the reported key, in place of the trust on first use of SEC-006. A key that differs is the warning of SEC-007. No tool accepts a key (MCP-005). Source: tyxak/remotepower@f08333b `client/remotepower-agent.py:9726-9757,16956` and `server/cgi-bin/webterm_handlers.py:255-290` (MIT, port). A bet of the all-in-one sweep (remotepower-05).
- **MET-047.** Proposed; not approved (OD-56). When the daemon stops in order (a stop of its service, a shut-down of the machine), it must send one last push that says so. The hub then shows "Stopped" with the time, not a stale device (MET-018), and sends no Down notification for the stale metrics. Source: tyxak/remotepower@f08333b `client/remotepower-agent.py:17769-17786` and `server/cgi-bin/api.py:22475-22497` (MIT, port). A bet of the all-in-one sweep (remotepower-07).

MET-033 to MET-044 come from the monitoring sweep of 2026-11-28, as CHK-015 says. MET-043 and MET-044 are approved (R-NEW-monitorhealth, OD-38); the others are not approved. A new series or a new field in a batch changes K8 (`contracts/daemon-push.md`) and needs a ruling first (CON-001).

- **MET-033.** Pressure (Linux). Not approved (OD-33). The daemon and the SSH collector must read the iowait and the steal of the CPU in percent, the swap use in percent and bytes, the swap in and out in pages per second, the values of `/proc/pressure` (cpu some, memory some and full, io some and full, as 10-second averages) and the count of OOM kills. Each is a series. Today iowait counts as idle (`crates/daemon-core/src/readings/linux.rs:5`). (Sweep idea 8. Sources: Beszel `agent/cpu.go:30-31,82-83` at `henrygd/beszel@9305992`, MIT, copy with the notice; Netdata `src/collectors/proc.plugin/proc_vmstat.c:152-165` and `proc_pressure.c:5-60` at `netdata/netdata@8939dfd3`, GPL-3.0-or-later, idea only.)
- **MET-034.** Container series. Not approved (OD-33). For each running container of a device (HOST-013), the daemon must push the CPU percent from the counters of the container, the memory in bytes without the inactive file cache, the network in and out, and the block read and write. The key is the container ID. A value that the daemon cannot read is absent, not 0 (MET-007). The daemon reads at most 50 containers in one sample. The Containers tab shows the values ([hosted-applications-plan.md](../plans/hosted-applications-plan.md)). (Sweep idea 9. Sources: Pulse `internal/dockeragent/collect.go:597-623,1388-1415` at `rcourtman/Pulse@e6d4b3a`, MIT; Beszel `agent/docker.go` at `henrygd/beszel@9305992`, MIT. Copy with the notice. The cap of 50 is a proposal.)
- **MET-035.** Drive identity (Linux). Not approved (OD-33). MET-027 must also read the `SERIAL`, `WWN` and `MODEL` columns of `lsblk`. The hub keys a drive by its WWN, else by a hash of the model and the serial number, else by its kernel name. The kernel name stays a label. When two drives have the same key, both use their kernel names and the hub writes one event. The operator can give a drive a name. A serial number does not go to a log (HWI-006 of [power-health.md](../proposals/power-health.md)). This changes the key of `metrics.drives` (K2; today `(device_id, name)`, `crates/hub/migrations/0714_metrics_drives.sql:30-41`) and the labels of MET-028 (K8). It comes before HWH-001, so that the health history of a drive keeps one key. (Sweep idea 36. Sources: Kula `internal/collector/disk_identity.go:61-106,165-198` at `c0m4r/kula@58c4ac8`, AGPL-3.0, idea only ("or later" grant not settled), idea only; Scrutiny `collector/pkg/detect/scrutiny_uuid.go:7-16` at `AnalogJ/scrutiny@0b8162d`, MIT. Scrutiny hashes the model, the serial number and the WWN together, so a new firmware value splits the history; this rule does not.)
- **MET-036.** Clock offset. Not approved (OD-33). Each batch must give the time at which the daemon sent it. The hub stores the difference from its own time as a series. When the difference is more than 5 seconds, the device shows "Clock not synchronised". MET-017 refuses a point more than 60 seconds in the future, so a large offset loses points. (Sweep bets uptime-kuma-08 and kula-14.)
- **MET-037.** Inodes and folders. Not approved (OD-33). For each mount of MET-029 the daemon must read the inode use in percent. The daemon configuration on the device can name up to 10 folders, for example worktrees or a build cache, and the daemon reads the size of each once each 15 minutes. The hub does not send a path to the daemon (MET-013). (Sweep bets glances-06 and checkmate-with-capture-agent-25.)
- **MET-038.** Values in a container. Not approved (OD-33). In an LXC container the daemon must read the CPU and the memory from the cgroup of the container, not from the host. On a device with ZFS, the memory use must not count the ZFS ARC as used. (Sweep bets beszel-25 and glances-13.)
- **MET-039.** Values from a file. Not approved (OD-33). The daemon configuration on the device can name one file with up to 20 values, each with a name and a unit. The daemon reads the file with each sample and pushes the values as series. A value that it cannot read is absent. The daemon opens no socket for it (MET-020). (Sweep bets beszel-19 and kula-13.)
- **MET-040.** Long ranges. Not approved (OD-34). MET-003 gets the ranges 30 days, 90 days and 1 year. The hub reads the hour aggregates for 30 days and the day aggregates for 90 days and 1 year; it keeps them 90 and 730 days (`crates/hub/src/fleet/metrics/retention.rs:15-23`). This changes MET-003, the `MetricRange` enum (K1) and `apps/client/src/lib/metrics/ranges.ts`. The command line and the MCP server take the same ranges (MCP-041 of [cli-mcp-plan.md](../plans/cli-mcp-plan.md)). (Sweep idea 4. Source: Netdata `src/web/api/queries/query-plan.c:122-167` at `netdata/netdata@8939dfd3`, GPL-3.0-or-later, idea only.)
- **MET-041.** Zoom. Not approved (OD-34). On a metric chart the operator can drag to zoom, pinch on a touch screen, and go back with "Zoom out" or the Back button. A zoom shows at least 12 points. The start and the end of a zoom are in the address of the page, as the range is today (`?range=`, `apps/client/src/routes/devices/[id]/page.metrics.test.ts:97`). Where the hub keeps them, the operator can show the average, the minimum or the maximum. (Sweep idea 40. Sources: Kula `internal/web/static/js/app/history-navigation.js` at `c0m4r/kula@58c4ac8`, AGPL-3.0, idea only; Pulse `frontend-modern/src/components/Workloads/GuestDrawerHistory.tsx` at `rcourtman/Pulse@e6d4b3a`, MIT.)
- **MET-042.** Live chart. Not approved (OD-34). While the detail view of a device is open, its daemon pushes each second. It goes back to MET-014 when the view closes, and after 5 minutes at the latest. This changes MET-014 and needs a signal from the hub to the daemon, which MET-013 does not permit now. (Sweep bets beszel-18 and glances-17.)
- **MET-043.** Freshness. Approved (R-NEW-monitorhealth, OD-38). The device card and the detail view must show the age of the last batch, for example "Last report 12 s ago". Each batch gives the names of the readers that failed and the reason, and the detail view lists them as "Could not read". Today the client has only the flag of MET-018 (`apps/client/src/routes/devices/[id]/overview/side/side.ts:94-98`), K1 has no time of the last batch, and a batch has no list of failed readers, so this changes K1 and K8 under CON-001. (Sweep idea 33. Source: Capture `capture/internal/metric/metric.go:127-168` at `bluewave-labs/capture@a402c41`, AGPL-3.0, idea only.)
- **MET-044.** Footprint. Approved (R-NEW-monitorhealth, OD-38; reworded). The daemon must read its own CPU percent, resident memory and disk writes. For each minor version, the user documentation publishes these values, read on one Linux and one macOS device. A release does not wait for a measurement: a push to `main` releases with no approval (R-182, R-198). The specification gave no figure before. Netdata, Glances and Kula publish one (Netdata `docs/netdata-agent/sizing-netdata-agents/README.md:7-9`, GPL-3.0; Glances `glances-v4-vs-v5.md:22-38`, LGPL-3.0-only; Kula `docs/user/15-service-management.md:50-58` and its own series of CPU, memory and open files in `internal/collector/self.go:14-30` at `c0m4r/kula@58c4ac8`, AGPL-3.0; idea only for each). Beszel says only "Lightweight" (`readme.md:16` at `henrygd/beszel@9305992`).

MET-048 and MET-049 are proposed and not approved (OD-65 and OD-67). They are not built. Source: the agent multiplexer sweep of 2026-11-28 (the vault note Ideas from Agent Multiplexers, item 28 and a bet).

- **MET-048.** An agent section of `anima-daemon doctor` (MET-023). For each agent program that the runner of threads can start (Claude Code and Codex), the doctor must print one line with: the path of the copy that a start runs (the search of the runner, TH97 of [agent-threads.md](../proposals/agent-threads.md)); the version from the probe of the program (CAP-022 and CAP-025 of [compute-plan.md](../plans/compute-plan.md): fixed arguments, an empty home folder); whether the version is in the range that the release of the daemon was tested with; and whether the sign-in item of the program exists. The doctor must look only whether the item exists, as the runner does (TH99), and must never read its secret, the account name or a limit (CAP-025, LOG-007). For `git` and `gh`, it prints only "installed" and the version; it sends no request to a network (CAP-022, MET-020). A program that is not installed is a warning; it is a failure only when a thread of this device names that program. A version above the tested range is a warning. The option `--json` must print the same lines as one JSON document, with the result and the next step of each check. The doctor changes nothing (MET-002): it does not update or install a program. The view of the agent programs of all machines is AGL-014 of [agent-layer.md](../proposals/agent-layer.md), not this requirement. Proposed, not approved (OD-65).
- **MET-049.** Copies of one disk image. At enrolment (MET-012), the daemon must keep a mark of its machine beside its token: the instance ID of cloud-init when the machine has one, else the HMAC-SHA256 of the machine ID of the operating system with a fixed Anima key, as R-058 describes. At each start, the daemon must compare the mark with its machine. When the two are different, the daemon is on a copy: it must not push, it must say "This machine is a copy of an enrolled machine. Enrol it again." in its log and in `anima-daemon doctor`, and it must not change or remove the token file. The hub must keep the mark of each token and must refuse a push that gives one token with a different mark. The device page must then say that a copy of the machine tried to push. Proposed, not approved (OD-67).

Evidence for MET-048. MET-023 is approved (R-115) and not built: a search of the tracked Rust files at 9491da4dd found no `doctor`, and [s5-access-tasks.md](../plans/one-click/s5-access-tasks.md) records "MET-023 (`doctor`, not built)". The parts exist: the probes of `claude` and `codex` (`crates/daemon-core/src/inventory/tools.rs:55-56`), the version question before a start (TH97, `crates/daemon/src/threads/runner/silence.rs:1-4`), the search of the copies (`crates/daemon/src/threads/runner/login/copies.rs`) and the look at the sign-in item that never reads its secret (TH99, `crates/daemon/src/threads/runner/login/sign_in.rs:1-12`). No list of tested versions exists today; it is a new fact that the release must hold. [agent-layer.md](../proposals/agent-layer.md) Section 4 names this subject for the owner of MET-023 and keeps the fleet view in AGL-014. An action "Update" of an agent program from a view of the fleet changes the device, so it is a clash with MET-002 and a subject for the owner of AGL-014 and of BOT-071 (a draft), not for the doctor. Source: Agent Orchestrator has a doctor with one probe for each agent program, `--json` and a count of the failures (`backend/internal/cli/doctor.go@e04c206:86-150`). Its licence is Apache-2.0; a port keeps the licence and the notice, and states the changes. Not verified: whether `gh --version` alone ever sends a request to a network.

Evidence for MET-049. A daemon today keeps only its token (MET-012), so the copies of one image push as one device. The Anima OS enrolment names the machine from the first 12 characters of `/etc/machine-id` (`crates/anima-os-session/src/linux/enrollment.rs:97-102`), so two copies that keep the same file get the same name. Source: Orca records an instance ID with its server identity and makes a new identity when the ID changes (`docs/site/content/docs/remote-servers.mdx@0ac67a2:248-257`). Its licence is MIT; this is an idea, with no copy. The mark of the token needs a change of `contracts/daemon-push.md` (K8), which needs a ruling (CON-001). The key of the private link of a copy is a subject for the owner of the link, not for MET-049 (Section 3 of [spare-computer-os.md](../proposals/spare-computer-os.md) names the owners). Not verified: which images of the providers keep `/etc/machine-id` in a copy, and whether each provider gives a cloud-init instance ID.

### 6.7 Device detail view

The operator clicks a device card to open the device detail view.

- **DEV-020.** The header of the device detail view is the detail bar (UR-7, D16). Its first row is the breadcrumb "Devices / name": the "Devices" link back to the list, then the operating system's mark and the device name as the `h1`. After the name come the combined status (DEV-006) with the access warning badge, in a polite live region, and the host and, when it differs, the IP address in the monospace font. At the row's right end are one primary split button to connect, "Set up screen sharing" where R-079 offers it, the Web button when the device has web interfaces, and a ghost Edit button that opens the Settings tab; in a narrow window the actions take a row of their own. When the device is not up, one sentence under the row says why (the reason of D18, from its checks) with a Review link to the Checks tab. The tabs are the bar's last row, underlined, not buttons. The bar and the tabs pin to the top of the window as the page scrolls; once pinned, the reason folds away and stays on the status as a tooltip. While the device loads, and for an address with no device, the bar shows only the back link and keeps its height.
- **DEV-021.** The name and the status must always be visible; a name that is too long ends with an ellipsis and the full name is available as a tooltip that never covers a button. The kind, the operating system's name and the tags are not in the bar; the Settings tab shows them in its form.
- **DEV-022.** The split button's main action is the first protocol that connects, in the order SSH, RDP, VNC; when none does, it is SSH's "Test SSH" (an SSH device with no accepted host key) or "Set up SSH". Its menu holds the other protocols, those that connect first; a protocol that is not set up reads "Set up SSH" or "Set up RDP" with a "+" and opens the Settings tab of the device at that section, never a session. VNC is offered only when it is on.
- **DEV-023.** While its data loads, the device detail view must show a loading skeleton for the header and the first tab. If the load fails, it must show an error state with "Retry" (UI-030).
- **DEV-024.** The SSH host key fingerprint is not shown in the Overview. A "Host key" row shows its state ("Trusted", "Changed") and the fingerprint is in its HelpTip.
- **DEV-028.** The Settings tab saves each change as the operator makes it (UR-7, D17); it has no Save or Cancel button. It is one column of sections, Device, Monitoring, Connections, and Sessions and files, with an "On this page" index beside it that is hidden in a window narrower than 1101 px. Each setting puts its label and hint on the left and its control on the right. A switch, a segmented control, a stepper or a tag saves at once; a text field or a select saves when the operator leaves it or presses Return. Beside the label, "Saving…" turns into "Saved", which fades. A value that fails validation (DEV-010) or that the hub refuses is never shown as saved: it stays as typed, its input is outlined, and one line under the fields says why. Connections has one row per protocol with a summary and an on/off switch, or "Set up" for a protocol that is not set up. A stored secret is a row, "Stored, in the hub, encrypted", with Replace and Remove; Replace opens its own field with "Save password" and Cancel, and the secret is sent only from there (DEV-011, DEV-012). The SSH row holds the host key and the connection test (DEV-013); the VNC warning is one sentence in the warning colour; the macOS Remote Login button shows only for a Mac. The session limit is a stepper, and upload, download, copy and paste are pairs of switches. Each change is sent through the existing whole-device write, so it adds no hub function (CMD-030).
- **DEV-029.** Response chart. Not approved (OD-34; monitoring sweep of 2026-11-28, as CHK-015 says). The Checks tab must chart the response time of a check for 3 hours, 24 hours, 7 days and 30 days, on a time axis, from the aggregates (CHK-011). It shows the average as a line and the minimum to the maximum as a band. A Down time is a gap, and Down and maintenance times are bands below the line. Today the chart shows the last 100 heartbeats on a step axis (`apps/client/src/routes/devices/[id]/checks/ResponseChart.svelte`). The aggregate tables keep only the average (`crates/hub/migrations/0300_checks_schema.sql:100-160`), so the minimum and the maximum need new columns (K2). (Sweep idea 24. Source: Uptime Kuma `src/components/PingChart.vue:307-350` and the migration `2023-12-21-0000-stat-ping-min-max.js` at `louislam/uptime-kuma@ddbf686`, MIT, copy with the notice. Uptime Kuma stops at 1 week; 30 days is from Gatus.)
- **DEV-030.** Heartbeat detail. Not approved (OD-34). Each beat of the heartbeat bar shows its time, status, response time, message, retry count, and if it sent a notification. The detail shows on hover, on tap and on keyboard focus. A tap or Return keeps the detail open, and the arrow keys go to the next beat. (Sweep idea 34. Source: Peekaping `apps/web/src/components/heartbeat-tooltip-body.tsx:19-66` at `0xfurai/peekaping@93e8c86`, MIT, copy with the notice. The tap and the keys are the design of Anima.)
- **DEV-031.** Listening ports. Not approved (OD-42). The daemon reads the TCP ports that listen on the device and the program name of each, never its command line (CAP-025). The Overview tab lists them. Each row has "Add a check", which opens the check form with that port. The ports are a new field of a batch (K8, CON-001). R-115 put read-only service discovery in its later list. (Sweep bet netdata-29.)
- **DEV-032.** Machine cost. Not approved (OD-42). The Settings tab of a device has an optional price, a billing period and a renewal date. The Devices page can show the cost for one month of all devices. The hub sends a Reminder notification 7 days before a renewal. (Sweep bets nezha-18 and komari-18.)
- **DEV-032:** A note from the all-in-one sweep of 2026-11-28 (the note "Ideas from All-in-One" of the business vault, ideas nezha-02 and nezha-09); the requirement does not change, and OD-42 decides it. Nezha keeps more facts of a plan than DEV-032 lists: a start and an end date, automatic renewal, a billing period of a day, a week, a month or a year, an amount where 0 is free and -1 is usage-based, the traffic allowance, the bandwidth, IPv4 and IPv6, and the route. Its form checks each value, and its card shows the days that are left with a bar. Nezha keeps these facts as JSON in a note; in DEV-032 they are typed fields of the device. Source: hamster1963/nezha-dash-v2@1dd038bea `src/lib/utils.ts:218-253` and `src/components/billingInfo.tsx:1-80` (Apache-2.0, port with the notice); nezhahq/admin-frontend@87f65c211 `src/lib/public-note.ts:10-80` (WTFPL, port). Nezha also counts the traffic of a billing period: a rule adds the traffic in, out or both from the start of the period, and alerts at a minimum or a maximum; the card shows the traffic that was used against the allowance. The sweep gives the reason: a VPS plan often limits the traffic of a month, and more traffic can cost money. Source: nezhahq/nezha@583b95cca `model/rule.go:32-49,321-410` and `model/service_api.go:42-51` (WTFPL, port); hamster1963/nezha-dash-v2@1dd038bea `src/components/CycleTransferStats.tsx` (Apache-2.0, port with the notice). Today the hub keeps only the rates `NetworkInBps` and `NetworkOutBps` (`crates/hub/src/fleet/metrics/model.rs:24-25`), and `type Device` has no field for a price, a renewal or an allowance (`contracts/schema.graphql`). A total for a period needs byte counters from the daemon (K8); a total that the hub adds from the rates is only an estimate. An alert over the allowance is a rule of NOT-009.
- **DEV-039.** Proposed; not approved (OD-57). Change report. For each device with a daemon, the hub must keep snapshots of the containers, the ports that listen, the mounts and the programs, and report the changes between two snapshots. It matches each item by its identity and gives one kind from a fixed list: gone, new, replaced, image, state, port, disk, not read. Written rules leave out noise, for example a new process identifier. The Logs tab shows the changes on a time line around the start of an alert, with the changes of the configuration from the audit log. The MCP read `anima_device_changes` returns them, with `compared: false` when there is no earlier snapshot. Source: Higangssh/homebutler@9472276 `internal/report/diff.go:20-89` and `docs/report.md:13-60` (MIT, port). All-in-one sweep, idea 24. Today nothing compares two states of a device. The ports and the programs need fixed reads of the daemon that send no command line (CAP-021, CAP-025 of [compute-plan.md](../plans/compute-plan.md)).

The view has these tabs:

| Tab | Content |
| --- | --- |
| Overview | Status, uptime percentage (24 hours, 7 days, 30 days), metric charts |
| Checks | The list of checks, heartbeat history, response time chart |
| Containers | The Docker containers of the device in groups by Compose project with the state of each project, the log of the selected container with its search, level filter, wrap, timestamps and download, the details of the selected container, the mark of a newer image when the operator asks for it, and the lists of the images, the volumes and the networks (HOST-013, HOST-015, HOST-017 to HOST-021, R-149, R-150; [hosted-applications-plan.md](../plans/hosted-applications-plan.md)) |
| Sessions | Session history for this device |
| Logs | Event log entries for this device (Section 3.8) |
| Settings | The fields of Section 6.2, saved as they change (DEV-028, D17) |

### 6.8 Notifications (Phase 3)

- **NOT-001.** The hub must send a notification when a check changes to Down and when it changes back to Up.
- **NOT-002.** The first channels must be webhook, ntfy, email (SMTP) and Apprise (through its HTTP API). Do not start the Apprise command line tool. The Mobile channel sends alerts through a configured HTTPS push relay (mobile plan M7-1).
- **NOT-003.** The operator must be able to select the channels for each check. A channel can be "on by default" for new checks.
- **NOT-004.** Each channel must have a "Send test" button.
- **NOT-005.** The operator must be able to set a resend interval: send the notification again after each N Down heartbeats.
- **NOT-006.** The hub must send a notification when a TLS certificate expires in less than the set number of days. The default values are 21, 14 and 7 days. The same rule applies to domain expiry checks, with the same thresholds. The hub must send one notification for each threshold for each certificate or domain. A renewed certificate starts again. (D-22, R-081)
- **NOT-007.** The operator must be able to change the message text with a template.
- **NOT-008.** The hub must send a notification when a disk forecast (MET-021) first falls inside 7 days, and again inside 3 days. It sends one notification for each threshold for each disk. A forecast that goes past 14 days starts again. A fast rule is a third threshold: when the free space of a disk divided by the growth of its used bytes in the last hour is less than 8 hours, the hub sends one notification. That threshold starts again only when the same time is more than 48 hours, so that a burst does not notify twice. The fast rule needs no 24 hours of data. Source of the fast rule: Netdata (GPL-3.0-or-later), `src/health/health.d/disks.conf@8939dfd3:54-81`; an idea only, written new. (R-115; the fast rule added by R-NEW-diskforecast, OD-40.)
- **NOT-022.** Approved (R-NEW-webhooksign, OD-NOT1). The hub must sign each webhook in the form of Standard Webhooks: the headers `webhook-id` (the same for each retry: the identifier of the queued notification, `OutboxId` of `crates/hub/src/fleet/notifications/model.rs:178-179`, not the `DeliveryId` that the hub makes for each try in `dispatch/claimed.rs:66`), `webhook-timestamp` and `webhook-signature` (`v1,` and the HMAC-SHA256 of `id.timestamp.body`, in base64). A receiver refuses a time that is more than 5 minutes old. The secret is a secret of the channel, as its URL and its headers are (from NOT-019, which R-NEW-delivery joined to this requirement). The settings of a webhook channel must show the secret one time and let the operator roll it; during a roll the header holds two signatures. The documentation must give a verifier that compares in constant time. From the mesh VPN sweep of 2026-11-28 (the note "Ideas from Mesh VPN" of the business vault): tailscale/tailscale@1477913 `docs/webhooks/example.go:65-149` (a different header, `t=<ts>,v1=<hex>`; BSD-3-Clause); zerotier/ztchooks@530ea93 `hooks.go:50-81` (it signs `timestamp,body`; do not mix the two forms). Today the settings of a webhook hold a URL and secret header values only. The hub already uses the `hmac`, `sha2` and `base64` crates (`crates/hub/Cargo.toml`). The same form is in CloudCLI (`server/modules/notifications/services/webhook-notifications.service.ts:262-266,446-451` at siteboon/claudecodeui@de4c768, AGPL-3.0, idea).

NOT-009 to NOT-020 come from the monitoring sweep of 2026-11-28, as CHK-015 says. NOT-009 and NOT-010 are approved (R-NEW-devicealerts, OD-28), NOT-011 to NOT-014 (R-NEW-phonenotify, OD-35), and NOT-015, NOT-016, NOT-017 and NOT-020 (R-NEW-delivery, OD-36), and NOT-018 (R-NEW-monitorhealth, OD-38); NOT-019 is joined to NOT-022, which is approved (R-NEW-webhooksign, OD-NOT1). Today the kinds of a notification are Down, Up, StillDown, CertificateExpiry, DomainExpiry, Test and Reminder (`crates/hub/src/fleet/notifications/model.rs`).

- **NOT-009.** Metric alerts. Approved (R-NEW-devicealerts, OD-28). The operator can make an alert rule for the CPU, the memory, the use of each mount, the GPU usage, the load average, a low battery charge (MET-032), and the readings of MET-033 and HWH-006 when they exist. A rule has a trigger value, a clear value and a time, 5 minutes by default. It fires when the average over the time passes the trigger value. It clears when the average comes back past the clear value. When less than 80 percent of the points of the time are present, the result is Unknown and the rule does not change. A rule applies to all devices or to the devices of a tag, and one device can have its own values. A fired rule sends a notification of a new kind, Metric, with the value and its unit. MET-004 does not change. A new hub starts with three rules for all devices: the CPU (trigger 80 percent, clear 75 percent), the memory (85 percent, clear 80 percent) and the use of each mount (90 percent, clear 85 percent), each over the default time. They have no notification channel, so they send nothing until the operator gives them one; a fired rule shows on the device page and in the "Needs attention" list (DEV-026). The operator can change or delete each one. A reset makes the three rules again, and the hub never changes a rule that the operator changed (R-NEW-devicealerts; the values of Pulse `internal/alerts/default_config.go:15-17` at `rcourtman/Pulse@e6d4b3a`, MIT, and the rule of ThinRemote below). (Sweep idea 1. Sources: Beszel `internal/alerts/alerts_system.go:39-170` at `henrygd/beszel@9305992`, MIT; Pulse `internal/alerts/windowed_metric.go:100-169` and `canonical_metric.go:230-244` at `rcourtman/Pulse@e6d4b3a`, MIT; Nezha `model/alertrule.go:48-118` at `nezhahq/nezha@583b95c`, WTFPL. Copy with the notice. Beszel has no separate clear value; Pulse has.)
- **NOT-009:** A note from the all-in-one sweep of 2026-11-28 (the note "Ideas from All-in-One" of the business vault, idea thinremote-01); the requirement did not change, and OD-28 decided it: R-NEW-devicealerts makes default rules with no channel, with the values of Pulse, not those below. ThinRemote makes a set of default rules when it is set up. It makes a rule only when the rule is missing, so it never changes a rule that the operator tuned; a reset makes the defaults again. Each rule uses the average of 5 minutes, and is checked each minute. The defaults are: CPU over 85%, memory over 80%, the root file system over 75%, swap over 50% and the CPU temperature over 80 °C, and a rule for a device that stops sending metrics. The rules have no notification channel at first. For NOT-009, these values can be the rules for all devices that a new hub has, and the operator can change or delete each one. The swap rule needs MET-033, and the temperature rule needs HWH-006, as NOT-009 says. NOT-010 is the rule for a device that stops sending. ThinRemote gives that rule a higher severity; Anima has no severity (NOT-013). Source: Thin-Remote/thinr-agent@4d5326598 `src/thinr/auth/auth_manager.cpp:613-963,986-1010` and Thin-Remote/thinr-docs@47ac4a855 `docs/device-agent/monitoring-and-alarms.md:45-58` (MIT; the values are an idea). Today MET-004 marks a metric over 85% as degraded (`apps/client/src/lib/metrics/units.ts:5`), and the hub keeps no alert rule.
- **NOT-010.** Device offline. Approved (R-NEW-devicealerts, OD-28). When a device with a daemon stays stale (MET-018) for a grace time, 5 minutes by default, the hub sends one notification of a new kind, Device offline, for that silent time. When batches come again, it sends one notification of the kind Device online, and only after a Device offline. The hub keeps the start of the silent time in the database, so a restart of the hub does not start the grace time again. For 60 seconds after the hub starts or wakes, it sends no Device offline. While a device is offline, the hub holds the Down notifications of the other checks of the device and sends one message: "<device> offline, N checks affected". MET-018 does not change: a stale device is not a Down check. (Sweep idea 2 and the bets gatus-21 and netdata-05. Sources: Beszel `internal/alerts/alerts_status.go:52-96,204-239` at `henrygd/beszel@9305992`, MIT, copy with the notice; Komari `utils/notifier/offline.go:129-164` at `komari-monitor/komari@d47a051`, MIT, which shows the fault of a pending time kept only in memory. The single message for a device is the design of Anima: Gatus cannot know which checks share a machine.)
- **NOT-011.** Priority for each kind. Approved (R-NEW-phonenotify, OD-35). The ntfy channel must have one priority for each kind: Down, Up, reminders (StillDown, Reminder), CertificateExpiry, DomainExpiry and Test, and each new kind (Metric of NOT-009, Device offline of NOT-010) when it is approved; each can be Off. The channel sends the ntfy tag `red_circle` for Down and `green_circle` for Up. Today the channel has one priority for all kinds (`crates/hub/src/fleet/notifications/channels/ntfy.rs:16-26,73-77`). (Sweep idea 5. Source: Healthchecks `hc/integrations/ntfy/transport.py:10-45` and `hc/api/models.py:86-109` at `healthchecks/healthchecks@c1039ad`, BSD-3-Clause, copy with the notice. A priority for reminders is the design of Anima.)
- **NOT-012.** A link to the check. Approved (R-NEW-phonenotify, OD-35). The ntfy channel must send a `Click` link that opens the check in the Checks tab of its device in the client (`apps/client/src/routes/devices/[id]/checks/`). The hub builds the link from its own public origin (`ANIMA_PUBLIC_ORIGIN`, `crates/hub/src/config.rs:38`) and the identifiers of the device and the check only, never from the text of a template or from the check target. The link holds nothing of the check target (no user name, password, query or fragment), no token (never the push token of a push check), no value for tracking, and no host of a redirect between the phone and the hub. The link opens only where the client can reach the hub (SEC-008, NET-003). The link goes on the ntfy channel only: the rule of `crates/hub/src/fleet/notifications/encode.rs:12-14` stays, so nothing in a notification adds a link for Apprise, and the webhook gets the identifiers through NOT-015. The Mobile channel opens the page through M7-2 and M7-3 of [mobile-plan.md](../plans/mobile-plan.md). (Sweep idea 6. Sources: Peekaping `apps/server/internal/modules/notification_channel/providers/common.go:59-71,106-129` at `0xfurai/peekaping@93e8c86`, MIT, for the link and the removal of credentials; Gatus `alerting/provider/ntfy/ntfy.go:171,204` at `TwiN/gatus@d3d15d0`, Apache-2.0, for the `Click` field. Corrected 2026-11-28: Uptime Kuma, Healthchecks, Peekaping, Pulse and Kener each send a link for each check, built from an identifier; Uptime Kuma's ntfy "view" action sends the monitored URL with its credentials, which this requirement forbids.)
- **NOT-013.** Quiet hours. Approved (R-NEW-phonenotify, OD-35). The operator can set quiet hours: the days of the week, a start, an end and a time zone (MW-001). They are off by default. During quiet hours the hub holds the notifications of the kinds that the operator selects, for example Metric, Device offline and CertificateExpiry. At the end it sends each held notification, in order, and drops none. A held notification is not a failed delivery. The hub does not hold a Down of a check that is Critical (CHK-025, approved by R-NEW-critical). Today quiet hours exist only in the compute policy (CAP-010). (Sweep idea 10. Source: Pulse `internal/alerts/config/types.go:91-105` and `internal/notifications/quiet_hours_queue.go:16-80` at `rcourtman/Pulse@e6d4b3a`, MIT, copy with the notice. Corrected 2026-11-28: Pulse holds each alert that is not critical, and a critical one only when its category is selected, `internal/alerts/notification_policy.go@e6d4b3a:604-626`.)
- **NOT-014.** Values in the text. Approved (R-NEW-phonenotify, OD-35). A template (NOT-007) gets three more values: the length of the down time in an Up notification, the names of the other Down checks of the same device ("also down: X, Y"), and the response time with its unit. Today a template has 7 values (`crates/hub/src/fleet/notifications/template.rs:19-47`). A metric value comes with NOT-009, and a drive value with HWH-008. Under MOB-070 (R-NEW-pushseal, OD-M21), a push to the Anima.ing relay holds these values only in its sealed part, which only the phone can open. (Sweep idea 22. Source: Healthchecks `hc/api/models.py:1417-1433` and `hc/api/transports.py:87-103` at `healthchecks/healthchecks@c1039ad`, BSD-3-Clause, copy with the notice.)
- **NOT-015.** A body for agents. Approved (R-NEW-delivery, OD-36). The webhook body must also give the check and device identifiers, the path of the check in the client, the failure count, the retries setting, the values of a NOT-009 rule, the state (fired or resolved) and an outage key. The hub makes the outage key, and it is the same for each notification of one outage (CHK-016). The body holds no secret and no part of a check target that holds a user name or a password. Today the body gives names and no identifiers (`crates/hub/src/fleet/notifications/encode.rs`, `webhook()`). (Sweep idea 16. Sources: Kener `src/lib/server/notification/types.ts:3-21` at `rajnandan1/kener@fee2051`, MIT; Gatus `alerting/provider/pagerduty/pagerduty.go:79-160` at `TwiN/gatus@d3d15d0`, Apache-2.0. No one tool has this list.)
- **NOT-016.** Delivery rules. Approved (R-NEW-delivery, OD-36; reworded). The hub must send at most 6 notifications in one minute to one channel that reaches a person (ntfy, Apprise, Mobile and email); it puts the others of that minute in one message that lists them. A webhook channel has no such limit, so that each body of NOT-015 reaches the agent that reads it. An Up goes only to the channels that got the Down of the same outage. When a channel works again, the hub sends again, once, its retryable failures of the last 24 hours, at most 25. Today the hub decides an Up from the notified status of the check, not for each channel (`crates/hub/src/fleet/notifications/decision.rs:23-75`). (Sweep idea 30. Sources: Healthchecks `hc/api/models.py:1511-1544` at `healthchecks/healthchecks@c1039ad`, BSD-3-Clause, for the limit, which refuses and does not combine; Pulse `docs/ALERTING.md:105-111,230-238` at `rcourtman/Pulse@e6d4b3a`, MIT, documentation only.)
- **NOT-017.** Resend back-off. Approved (R-NEW-delivery, OD-36). NOT-005 gets a back-off setting: each resend comes after twice the Down heartbeats of the one before, up to a limit that the operator sets. (Source: Nezha `service/singleton/notification.go:20,565-570` at `nezhahq/nezha@583b95c`, WTFPL, copy with the notice: the first resend after 15 minutes, then each after twice the time before, up to 24 hours. Of the four tools that the sweep named, only Nezha backs off its resends: OpenStatus backs off the retries of one delivery, which the hub already has (`crates/hub/src/fleet/notifications/dispatch/retry.rs:10-15`), Healthchecks uses a fixed period and Scrutiny only turns repeats on or off.)
- **NOT-018.** Monitoring health. Approved (R-NEW-monitorhealth, OD-38; reworded). The client must show a banner when the check scheduler did not finish a run since a time, when a channel failed its last 3 deliveries, or when no channel is on. The banner names the cause and opens the place to correct it. For the scheduler, the hub keeps the time of the last run that it finished and compares it with the clock when the client reads it; it does not wait for the event of CHK-010, because the watchdog of CHK-010 runs inside the scheduler loop and stops with it (`crates/hub/src/fleet/checks/scheduler/schedule.rs:83-100`). A state that the hub cannot read is not shown as healthy. [deferred.md](../deferred.md) holds the related push status work (last attempt, last success, last error). (Sweep idea 33. Source: Pulse `internal/notifications/delivery_health.go:10-84` at `rcourtman/Pulse@e6d4b3a`, MIT, copy with the notice.)
- **NOT-019.** Signed webhooks. Joined to NOT-022 (R-NEW-delivery, OD-36): its form is Standard Webhooks (R-NEW-webhooksign, OD-NOT1), it is built as NOT-022, and this text is kept as the record. A webhook channel can have a signing key. The hub then sends the time and an HMAC-SHA256 of the time and the body in two headers. The key is a secret of the channel, as its URL and its headers are. Today the channel signs nothing (`crates/hub/src/fleet/notifications/channels/webhook.rs:1-3`). (Sweep bet pulse-rcourtman-30.)
- **NOT-020.** What to do. Approved (R-NEW-delivery, OD-36). A check and a NOT-009 rule can have a short text that says what to do when it fails. The text goes in the webhook body (NOT-015) and in the reads of the check and of its outage by the command line and the MCP server. (Sweep bets netdata-13 and openstatus-04.)
- **NOT-021.** Approved (R-NEW-signinalerts, OD-55). The hub must send a notification when a change happens that helps a take-over: a new API key, a new agent key, a change of a sign-in setting, a new trusted host key. The notification names the change and the actor (LOG-012 to LOG-020), never a value. Source: Termix-SSH/Docs@1cabcd3 `docs/security/your-server.md:29-40` (Apache-2.0, idea). A bet of the all-in-one sweep (termix-10). The hub already writes an audit entry and an event for a new or revoked API key (`crates/hub/src/fleet/access/keys/graphql.rs:130-149`); today each notification kind is a kind of a check (`notifications/graphql/enums.rs:45-53`). On the Anima.ing relay this notification holds fixed words only (MOB-070 of [mobile-plan.md](../plans/mobile-plan.md)).

### 6.9 Integrations (Phase 3)

- **INT-001.** The hub must supply a Prometheus endpoint at `/metrics` with the status, response time, uptime ratio and certificate days of each check.
- **INT-002.** Prometheus labels must not include values that change often.
- **INT-003.** The operator must be able to make API keys for the GraphQL API. Each key must have a scope (read or write), a "made for" value (a script that the operator runs, or an AI agent; LOG-015) and an expiry date. A key is `anima_` and 43 base64url characters. The hub must keep only the SHA-256 of a key. The expiry date is required and must be at most one year away. An API key must not manage API keys. It must not call `signInBrowser`, `startSession`, `openFiles`, `enrolAgent` or `revokeAgentToken`. It must not set or clear a device credential, and it must not decide where one is sent: it must not call `acceptHostKey`, `acceptServerCertificate`, `acceptVncServerCertificate`, `acceptWebCertificate`, `updateDevice` or `deleteDevice`. It must not call `setRetention`. (D-23, R-081, R-100, R-113)
- **INT-004.** Public status pages, incidents and status badges: [extensions-plan.md](../plans/extensions-plan.md) Section 4.17.2, the Status pages extension (R-241, OD-OBS14). Not approved (task OB1).
- **INT-005.** Device metrics on `/metrics`. Approved (R-NEW-integrations, OD-37; monitoring sweep of 2026-11-28, as CHK-015 says). The endpoint of INT-001 must also give, for each device with a metrics source, the last values of the CPU, the memory, the load, the use of each mount, the network and each GPU. The unit is in the name, for example `anima_device_memory_used_bytes`, and the item is a label (`mount`, `gpu`). The labels obey INT-002, so a kernel drive name is not a label before MET-035. A test checks the output against the rules of `promtool check metrics`. Today the endpoint gives only check series and `anima_device_status` (`crates/hub/src/fleet/checks/exposition.rs`). (Sweep idea 29. Sources: Kula `internal/web/prometheus.go` at `c0m4r/kula@58c4ac8`, AGPL-3.0, idea only; Glances `glances/exports/glances_prometheus/export.py:93-141` at `nicolargo/glances@3a840f1`, LGPL-3.0-only, idea only.)
- **INT-006.** Request limits. Approved (R-NEW-integrations, OD-37). The hub must limit the requests of each API key (INT-003) and of the whole API in a sliding window. Past a limit it answers 429 with `Retry-After`. The limits are on by default. When the operator revokes a key, its calls in progress stop. Today only the sign-in (`crates/hub/src/fleet/access/throttle.rs`) and the changes of an agent thread (`crates/hub/src/fleet/agent_threads/remote/pace.rs`) have a limit. R-241 asks for limits on the public path of the observability suite; this requirement is for the API. The vault note "Hosted Architecture" has the same item (HCL-025) for a hosted hub only. (Sweep idea 27. Sources: Peekaping `apps/server/internal/ratelimit/ratelimit.go:1-70` at `0xfurai/peekaping@93e8c86`, MIT, off by default there; Nezha `cmd/dashboard/controller/mcp_ratelimit.go:62-100` and `mcp.go:399-410` at `nezhahq/nezha@583b95c`, WTFPL. Copy with the notice.)
- **INT-007.** The hub reports that it works. Approved (R-NEW-integrations, OD-37). The operator can set one outside ping URL in Settings, for example a check of Healthchecks. While the check scheduler runs (CHK-010), the hub sends a request to the URL each minute. When the scheduler stops, the hub sends the URL with `/fail`. The hub keeps the URL as a secret. It refuses a URL with a user name, a fragment or an address of the hub itself (loopback, link-local or one of its own interfaces), and it does not follow a redirect. A free hosted hub sleeps (HM-R6 of [hosted-mode.md](../proposals/hosted-mode.md)), so this is for a hub that runs all the time. It is not the watchdog of [watchdog.md](../proposals/watchdog.md), which starts programs again. (Sweep idea 18. Source: Pulse `internal/monitoring/deadman.go:27,686-724,862` and `internal/notifications/deadman_config.go:10-110` at `rcourtman/Pulse@e6d4b3a`, MIT, copy with the notice.)
- **INT-008.** Approved (R-NEW-statuskey, OD-58). The hub must give a short JSON status: the counts of the devices that are up, down, degraded, in maintenance and that need attention (DEV-026). A token of its own reads only this status and nothing of GraphQL: an API key (INT-003) of the scope STATUS, which reads the status route and nothing else, and which no other scope covers, as the builder scope of BLD-022 does (`crates/hub/src/fleet/access/bearer/tests.rs:64-70`). The operator makes one key for each dashboard, with a name; the hub shows its secret once, and the operator revokes each key alone. The limit of INT-006 and the notification of NOT-021 for a new API key apply to it (R-NEW-statuskey). The token goes in a header, never in the address (R-020, LOG-007). The user documentation gives a card for Homepage and one for Home Assistant. Source: tyxak/remotepower@f08333b `docs/status-board.md:56-100` (MIT, idea; it puts the token in the address, which Anima does not do). All-in-one sweep, idea 19. Today `GET /metrics` (INT-001) gives Prometheus text to a key that can read all of GraphQL (`crates/hub/src/routing.rs:188-198`), and K1 has only the scopes READ and WRITE (`contracts/schema.graphql:61-64`). The REST sensor of Home Assistant and the Custom API widget of Homepage both send headers (`headers`, their documentation, read 2026-11-29). The count of the devices that need attention comes with DEV-026, which K1 does not have yet. The scope changes K1 and the route changes the HTTP surface of K7 (`contracts/conventions.md:75`) under CON-001.
- **INT-009.** Approved as changed (R-NEW-keynetworks, OD-59). An API key can have a list of networks, for example the VPN address of the machine of the agent. The list is set when the key is made and is fixed after, as the scope is. The hub compares the TCP peer that NET-002 reads (`ClientAddr`, never a header) with the list, refuses a request with that key from a different address with 403, and audits the refusal at most once a minute for each key and address. A key with no list works from each address that NET-002 permits. The form that makes a key offers the VPN nodes (`VpnNode.address`) and fills in their address; the hub keeps the address. The list changes K1 and K2 under CON-001. How a hosted hub behind a load balancer sees the address is not verified, as for NET-002. Source: webmin/webmin@b728b360f `acl/edit_user.cgi:339-351` and `miniserv-lib.pl:3164-3176` (BSD-3-Clause, idea); the form of the rule from azukaar/Cosmos-Server@fa0a652 `src/httpServer.go:596-627` (source-available: idea only). All-in-one sweep, idea 16. Today a key has an expiry and a time of last use, and no address. A key that is copied off its machine is then of no use.
- **INT-010.** Approved as changed (R-NEW-identitylock, OD-82). The operator must be able to lock one API key or one sign-in of the command line, with a message and an end time. While the lock is on, the hub refuses each call of that identity and returns the message. The lock also ends the calls in progress, the open streams and the live remote sessions of that identity, as a revoke does (INT-006). The lock ends at its end time, or when the operator removes it. Only the login of a person sets or removes a lock (D-23). The audit log records each lock, and each refusal at most once a minute for each identity (as INT-009). `anima` and `anima mcp` show the message after a fixed sentence that says not to retry. The lock changes K1 and K2 under CON-001. From the remote access sweep of 2026-11-28 (vault note "Ideas from Remote Access"). Source: gravitational/teleport@1283425 `docs/pages/identity-governance/locking.mdx:12-32` (AGPL-3.0, idea; in Teleport it is for Enterprise only).

### 6.10 Command line and MCP server

`anima` is the command line. It is one program for the operator and for scripts. It gives each function of the hub as a command, with a table for a person and JSON for a script.

`anima mcp` is the MCP server. It is a command of the same program. It gives the hub functions to an AI agent as tools, on standard input and standard output (MCP-001). It uses the same sign-in as the command line.

`anima tui` is a read-only full-screen view of the hub in a terminal. It shows functions that the command line already has (TUI-003, R-168). It is part of the command line and is not the client.

[cli-mcp-plan.md](../plans/cli-mcp-plan.md) owns the requirements `CMD-nnn` (command line), `MCP-nnn` (MCP server) and `TUI-nnn` (the full-screen view). This section gives only the rules that the other sections of this document depend on. The prefix `CLI-` in this document is for the client (Section 3.3), not for the command line.

Built state: the command line and the MCP server are built and are on `main`, in `crates/anima-cli/` (Section 13). The builder puts them in the installation artefacts (INS-002, branch `fix/bundle-anima`).

- **One API.** The command line and the MCP server use the same GraphQL API as the client (Section 3.7). They need no other route (CMD-003). The command line crate does not change the hub or a contract (CMD-005).
- **Order for a new function.** Build a new function in this order: the hub API, the command, the MCP tool, the client. The function is not complete until each of the three has it, or the plan gives the reason (CMD-030).
- **Coverage test.** A test compares the root fields of the API with the fields that the command line uses. A field that no command uses, and that is not a listed exception, fails the gates (CMD-031).
- **Sign-in.** The operator signs in with a login token (CMD-010). A script or an AI agent uses an API key (CMD-011). The limits of INT-003 stay: the hub applies them to each API key (MCP-003).
- **Three limits of the MCP server.** No tool takes or returns a secret (MCP-004). No tool makes a trust decision (MCP-005). No tool opens a session (MCP-006).
- **Three permission states.** Each tool is `allow`, `ask` or `off` (MCP-002). `allow`: the AI agent can call the tool. `ask`: a person approves each call (MCP-013). `off`: the tool is not listed and a call is refused. By default each read tool is `allow` and each change tool is `off`.
- **Who did it.** The MCP server must declare itself to the hub, so that the audit log records Agent (LOG-016).

## 7. Settings page

- **SET-001.** The Settings page must be available from the navigation bar.
- **SET-002.** Withdrawn (2026-11-11, UI redesign; it described the Phase 1 page). Replaced by SET-004.
- **SET-003.** The Settings page must show a "VPN" section with two lists under their own headings. "Sites": each site's name, its route in the monospace font and its router state in words (for example "Router: none set up", "Router waiting for approval" with an "Approve route" button on the row). "Computers": each node's name, its role and its address, with the key expiry as a status ("Expires in 3 days" as a warning, "Never expires" as plain text), and the nodes that are not in Anima marked as such. When the hub has no VPN picture, the section must say: "VPN status is not available. The hub cannot reach the VPN service." with the technical cause (no LocalAPI proxy, `ANIMA_TAILSCALE_LOCALAPI`, or no answer since the hub started) in a HelpTip.
- **SET-004.** The Settings page must show a section list beside the content on windows of `bp-wide` and above, and a section jump menu below that width. The sections are Account, Appearance, Hub, Routes, Stay awake, Notifications, Checks, Data retention, Updates, API keys, VPN and MCP; each has an anchor. Routes is in the group of the hub and the account (HOST-046, task H21 of hosted-applications-plan.md). The MCP section is in the desktop client only (MCP-018 to MCP-023; operator, 2026-11-13). The Stay awake section is in the desktop client only (AWK-004). The content column is at most `content-form` wide.
- **SET-005.** A section whose fields belong together has one "Save changes" button at its end, enabled only when something changed. A single toggle or choice saves at once and shows "Saved" inline. Every result (saved, failed, test passed) shows in a Notice inside its section.
- **SET-006.** The Updates section shows the version, the update state and "Check for updates". Packaging and signing details (Tauri packages, updater key, build host) are in a "Details for developers" Disclosure, closed by default.
- **SET-007.** Proposed; not approved (OD-60). Settings history. The hub must keep the last 10 versions of the settings of the hub, each with the actor, the time and the names of the changed keys, never a secret value. The operator can restore a version; the hub first keeps the state that it replaces, so that the restore can be undone. A change of a security setting (for example of sign-in or of API keys) asks for the password or an authenticator code again. The client can show a version before and after. Source: tyxak/remotepower@f08333b `server/cgi-bin/config_revisions_handlers.py:54-120` and `docs/config-history.md` (MIT, port); the second step from amidaware/tacticalrmm-web@6f1351a `src/components/logs/AuditLogDetailModal.vue:11-18` (Tactical RMM License: idea only). All-in-one sweep, idea 38. Today the audit log records the changed fields (`crates/hub/src/fleet/events/`); no earlier state is kept.

Known gap (interface review, 2026-11-13): the Settings page has no section list and no section jump menu. That part of SET-004 is not built.

A later version adds these items to the Settings page:

- Further palettes through the theme registry (UI-023).

## 8. Device management (withdrawn)

The Proxmox VE integration (PVE-001 to PVE-041) is withdrawn (R-109). Anima manages the operator's own compute resources directly, with the daemon (R-084), SSH and the remote access tunnels. It does not manage a hypervisor through the hypervisor's API. The IDs PVE-001 to PVE-041 are not used again. A later version may run virtual machines and containers itself; that function gets its own section when it is specified.

## 9. Delivery phases

| Phase | Content | Platforms |
| --- | --- | --- |
| 1 | Repository structure and quality gates (Sections 12 and 13). VPN setup: Headscale on the VPS, subnet routers, clients (Section 4.2). Design token build (Section 5.5), fonts and icons, motion helpers. Application shell, navigation bar, Nord theme, empty Settings page. Hub with authentication, GraphQL API, PostgreSQL and the three logs. Device list, add and edit device, tags. ICMP, TCP, TLS, HTTP(S), DNS, push and group checks. Maintenance windows. SSH sessions. | macOS, Linux |
| 2 | RDP and VNC sessions. Web interfaces. Wake-on-LAN. SFTP. Live session list. SSH metrics. More check types. Device detail view with charts. | macOS, Linux |
| 3 | Web client. Notifications. Prometheus endpoint and API keys. Settings page items. Metrics push daemon for macOS and Linux (`anima-daemon`), with GPU usage on Apple silicon (R-084). | macOS, Linux, Web |
| 4 | Withdrawn (R-109). | — |
| 5 | iOS client and Android client ([mobile-plan.md](../plans/mobile-plan.md)). The iOS device as a part-time member of the network (Section 10.1). | All |
| 6 | Site daemons for Wake-on-LAN and local checks. Traffic data (Section 4.3). | All |

Work outside the phases. This table has no row for work that is not part of a phase, and this document has no other record of it. Thus this note records it:

- The command line and the MCP server (Section 6.10) are built and are on `main`. They have no phase number.
- The `anima` program in the installation artefacts (INS-002 to INS-007) is built and has no phase number. A real release must still verify OD-16 to OD-18.
- The marketing website (SITE-001 to SITE-012) is built and not deployed (Section 3.12). The actor kinds (LOG-012 to LOG-020) are built, except the audit list of the client. They have no phase number.

### 9.1 Phase 1 acceptance criteria

1. The operator can start the hub, the gateway and PostgreSQL with one Docker Compose command.
2. A Mac at one site can open an SSH session to a device at a different site through the VPN. The Mac does not need a manual VPN connection step.
3. The operator can open the desktop client on macOS and on Linux.
4. The client shows the navigation bar with "Devices" and "Settings".
5. The Settings page shows an empty state.
6. The operator can add, edit and delete a device.
7. The device card shows the correct status within 2 check intervals after a device stops.
8. The operator can open an SSH session to a Linux device from the device card.
9. All colours in the interface come from the Nord tokens in Section 5.1.
10. The client gets all data through the GraphQL API. The device status changes on the screen through a subscription.
11. The audit log records each add, change and delete of a device.
12. No log contains a password, a private key or a token.
13. All colours, spaces, font sizes and motion values come from tokens. The token gate (TOK-003) passes.
14. Each motion role in Section 5.7.3 that Phase 1 uses has a reduced-motion form. The Phase 1 motion audit (Section 5.8) has no open finding of the classes "layout jump" or "wrong motion".
15. The CUPID gates (CQ-010, CQ-040, CQ-043) and the import graph check (REPO-004) pass in the gate script (`bun run gates`). The baseline file is empty.
16. "Release <version>" in the Builds view publishes a release through a builder (BLD-001 to BLD-070). An installed earlier build downloads it, shows the restart banner, and runs the new version after "Restart to update". A feed with a bad signature is refused and the app continues to run (UPD-001–012).

## 10. iOS constraints

These constraints apply to Phase 5. Record them now so that the earlier phases do not block them.

- iOS stops network connections when the application goes to the background. A session must reconnect when the operator opens the application again.
- iOS does not let the application run checks in the background. This is not a problem, because the hub runs all checks.
- The RDP session needs a software keyboard with special keys, for example Ctrl, Alt, Esc and the function keys.
- The interface must use the bottom navigation bar from Section 5.3.

### 10.1 The iOS device as a member of the network (R-110)

The iOS client is a full client for other devices. It is also a part-time member of the network: it contributes while the application is open. Nothing may depend on an iOS device being available.

- **IOS-001.** The iOS application must report its own device to the hub as a daemon while the application is in the foreground: battery level, charging state, thermal state, free storage and network type. The hub must show the device as Unknown, not Down, when the application is closed. iOS does not give system CPU or memory use.
- **IOS-002.** The operator must be able to broadcast the screen of the iOS device to the operator's own signed-in Anima clients (ReplayKit broadcast extension), view-only. The operator starts each broadcast. No other person can watch it (R-111). Remote control of an iOS device is not possible.
- **IOS-003.** The iOS application must keep an offline copy of the hub data in SQLite: devices, checks, recent metrics and the event log. The copy is updated while the application is open, and the client shows it with its age when the hub cannot be reached. The desktop clients may use the same copy.
- **IOS-004.** The operator may make an iOS device a backup store. While the application is open and on Wi-Fi, the hub sends encrypted, incremental database backups to it (R-113). The device stores only ciphertext; the key stays with the hub and the operator.

What iOS does not allow, so no phase plans it: control of the device, SSH, VNC or RDP servers, background agents, native or downloaded programs, builds (Xcode needs a Mac), and serving a database to other devices.

## 11. Open decisions

| Number | Decision | Recommendation |
| --- | --- | --- |
| OD-1 | User interface framework | SvelteKit in static mode. It makes small bundles and works well with Tauri. React is also acceptable. |
| OD-2 | Hub authentication method | One operator account with a password and a TOTP second factor. Add OIDC in a later version. |
| OD-3 | Desktop client without a hub | Not supported. A later version can add direct SSH from the Rust layer for offline use. |
| OD-4 | Hub on Proxmox | The operator can run the hub in an LXC container on the Proxmox node. |
| OD-5 | Time-series storage | Start with plain PostgreSQL and daily partitions. Add the TimescaleDB extension only if metric queries become slow. |
| OD-7 | Self-signed certificates in the Tauri web view | Test certificate pinning on macOS (WKWebView) and Linux (WebKitGTK) before Phase 2. If the web view cannot pin a certificate, open the interface in the system browser and show the pinned fingerprint next to the button. |
| OD-8 | Spring library | `motion` (vanilla API). It re-targets springs from the current velocity and works with Svelte and React. |
| OD-9 | Hub location | Hostinger VPS. The hub continues to operate when a site loses power or internet, and it can report that the site is down. Risk: a VPS breach exposes the device credentials (SEC-003 and SEC-004 decrease this risk). Alternative: the hub at home, and a small outside checker on the VPS. |
| OD-10 | Headscale or the Tailscale hosted control server | Headscale, because it keeps the control server under the control of the operator. Headscale does not have "Tailnet Lock" (devices must approve each new node). The Tailscale hosted plan has it. Verify this before Phase 1. |
| OD-11 | Gateway location | The gateway runs with the hub on the VPS. A session to a device at a site then goes VPS to site. If the latency is too high, a later version can run a gateway at each site (Guacamole supports a gateway for each connection). |
| OD-12 | Build trigger | Phase 2: the operator starts each release (Section 3.10). A later version can let the hub poll `main` and queue a release for each new commit. |
| OD-13 | Apple Developer ID | Closed by R-116 (2026-11-12): the operator has a Developer ID (team `7GDLG48PV6`). macOS builds are signed, notarized and stapled (BLD-083 to BLD-085), and the hub writes the macOS feed (BLD-068). |
| OD-14 | Compute workers (R-110) | The hub keeps a job queue for compute work. A job is a WebGPU (WGSL) compute shader with WebAssembly, so every client runs it: desktop, web and iOS (WebKit on iOS 26 has WebGPU). An iOS device works only in the foreground and on the charger, and stops when it gets hot. Built-in jobs can use Core ML. Before a phase depends on it: one test job on an iPad and a Mac, compared. Background GPU work on iOS 26 (continued processing tasks) is not verified. |
| OD-6 | Central log search | Not necessary now. A later version can send the process log to Loki or a similar system. |
| OD-15 | Contract change for the actor kinds (Section 3.8.1) | A programme ruling must approve the additions to K1, K2 and K7 before the build (CON-001). The ruling must also give the value of `AuditEntry.operatorName` for a Hub entry. |
| | | The operator decided it on 2026-11-13 ("I wanted do fix those here"), and it is built. Still to number in `docs/rulings.md`: the ruling for the K1, K2, K3, K6 and K7 additions, and for `operatorName` "Anima" on a Hub entry. |
| OD-16 | A second program in the bundle (INS-002, INS-007) | Decided by the implementation (2026-11-13); the operator must confirm. Mechanism: Tauri's external binary, `bundle.externalBin: ["binaries/anima"]` in the builder's `--config`. Tauri copies `binaries/anima-<target triple>` beside the app's executable: `Contents/MacOS/anima` on macOS, `usr/bin/anima` in the AppImage. For `universal-apple-darwin` it takes `binaries/anima-universal-apple-darwin`, which the builder makes with `lipo -create` from the `aarch64` and `x86_64` builds, as Tauri makes the app's own universal binary. The `tauri build` step of each architecture also needs its own `anima-<triple>`. Verified on this Mac: an unsigned local `tauri build --target universal-apple-darwin --no-sign` put a universal `anima` (`x86_64 arm64`) in `Contents/MacOS` beside `anima-desktop`, and it printed the release version. A missing file fails `tauri-build` (`resource path ... doesn't exist`). Verified by code reading: the macOS updater file is a `tar` of the stapled app folder, so it contains `anima`; the AppImage is the Linux updater file. Signing: the bundler is compiled into the Tauri CLI and its source is not in this repository, so it was not read. Its configuration says that the hardened runtime is on for executables (`bundle.macOS.hardenedRuntime`, default true), and the app has no entitlements file, so `anima` gets none. That the bundler signs the external binary with the Developer ID before it signs the app is not verified here. The pipeline now checks: `Contents/MacOS` holds exactly `anima-desktop` and `anima`; `codesign --verify --strict` of `anima`; `lipo -archs` of `anima` names `x86_64` and `arm64`; then, as before, `codesign --verify --deep --strict` of the app, notarization and stapling. Apple's notary service refuses a submission in which any executable lacks the Developer ID signature, the hardened runtime or a secure timestamp, so an accepted notarization (BLD-085) shows that `anima` has them. Only a real release on the macOS builder can confirm that the signature and the notarization pass. |
| OD-17 | The version of the `anima` program (INS-003) | Decided by the implementation (2026-11-13); the operator must confirm. The builder gives the release version to the Tauri configuration (BLD-043) and, as `ANIMA_VERSION`, to its `cargo build` of `anima`. `crates/anima-cli/build.rs` then sets `CARGO_PKG_VERSION` for the package, so `anima --version` and the MCP server print the release version. Without the variable, the crate version stays (a development build). A value that the builder's version rule refuses fails the build. The workspace version does not change. Verified: a local build with `ANIMA_VERSION=9.8.7` printed `anima 9.8.7` for both architectures. |
| OD-18 | The launcher for an AppImage, and the link after an update (INS-005, INS-007) | Decided by the implementation (2026-11-13); the operator must confirm. The AppImage runtime sets `APPIMAGE` (the real path of the file), `APPDIR` (the mount) and `OWD` (the folder the command was typed in), then runs `AppRun`, which runs the app's own executable with the arguments. `AppRun` cannot start a second program, so the launcher runs `"$APPIMAGE" --anima-cli "$@"`. Before it opens a window or uses a display, the app sees `--anima-cli` as the first argument and replaces itself (`exec`) with the `anima` beside it, in the folder `OWD`. Thus the arguments, standard input and output, signals and the exit code are those of `anima`, and a computer with no display works (it still needs FUSE, as every AppImage does). The launcher names the AppImage file, never the mount. `tauri-plugin-updater` 2.14 installs an AppImage update by moving the old file away and writing the new file at the same `$APPIMAGE` path with the same mode, so the launcher keeps working. A moved or deleted AppImage makes the launcher say so and exit with 127; the row then shows that the launcher points at another path. On macOS the updater exchanges the new app bundle with the old one at the same path (`renamex_np` with `RENAME_SWAP`, or two renames), so the link keeps working. Tested: the launcher with `/bin/sh` and a stand-in AppImage (arguments, input, exit code, a replaced file, a missing file). Not tested: a real AppImage on Linux, the `AppRun` of the bundler with the `--anima-cli` argument, and the variables that the GTK hook of `AppRun` adds to the environment of `anima`. |
| OD-19 | How the website reads the feed (SITE-003) | Two options: a build step of the website at each release, or a script in the page. A script in the page needs cross-origin read access to the release host, which is not verified. **Decided and built:** the build step. `bun run --cwd apps/site build` reads `<folder>/latest.json` and `<folder>/<version>/SHA256SUMS` from `ANIMA_SITE_RELEASE_SOURCE` (required: the release host URL; a folder only with `ANIMA_SITE_PREVIEW=1`, never on Vercel). It checks the shape and stops with no output when a file is missing or wrong. The feed has no checksum of the files, so the checksums come from `SHA256SUMS` of the version that the feed names. The page needs no script. |
| OD-20 | Domain name and host of the website (SITE-011) | Host decided: Vercel (operator, 2026-11-13). Domain open: the operator decides. The site is built and not deployed. |
| OD-21 | Analytics on the website (SITE-008) | Decided (operator, 2026-11-13): Vercel Web Analytics, and nothing else. Its script comes from the site's own origin and it sets no cookie. The operator enables it in the Vercel project at deploy time. |
| OD-22 | What the website can say about the paid hosted option (SITE-012; [work-plan.md](../work-plan.md) OD-W2, [other-operators.md](../proposals/other-operators.md)) | Nothing now. The proposal has no requirements. Add text only after the operator approves the words. |
| OD-23 | Does `anima-daemon` also ship by Homebrew or Cargo (INS-008, INS-010, INS-011; R-151) | **Proposed, not ruled.** The operator ruled for the command line because it "can operate alone" (R-151). The daemon is a separate program with its own install path (MET-019, MET-024, ROL-002) and runs for a long time with a service. The documents do not show that the command line bundles it: `crates/anima-cli` does not depend on it. Recommendation: no. The daemon stays outside the package managers until the operator says otherwise. |
| OD-24 | Which file does the Homebrew formula install, and does the release publish it with its SHA-256 (INS-010, INS-012) | **Decided (R-217, operator, 2026-11-19: "A: ready-made signed file"): the standalone file.** The text before the decision: The release would publish a standalone `anima` file for each target, with its SHA-256 in the release record (ROL-003). The formula would install that file. The other way, a formula that builds from source with Rust, is slower and has no signed file. Recommendation: the standalone file, because it matches the signed release and needs no Rust on the computer. |
| OD-25 | How the command line alone signs in to a hosted hub (INS-013; HMD-032, HMD-038, R-129) | **Decided (R-381, 2026-11-22): a sign-in by a one-time code, as `gh auth login` does, on a hosted and on a self-hosted hub; design in Section 3b of [vault.md](../../contracts/extensions/vault.md).** Before the ruling: `anima auth login` asks for a user name, a password and an authenticator code (CMD-010), and the hosted hub has no such account. The hosted sign-in in the specification is the device flow of WorkOS for the desktop application (HMD-032). A command line with no application has only an API key made in the application (`--with-token`). Recommendation: a device sign-in in `anima auth login` for a hosted hub, in the plan for hosted mode. Until then the Homebrew and Cargo command line works with a self-hosted hub, or with an API key. |
| OD-26 | Does the formula go in the operator's own tap before Homebrew's own repository (INS-010) | **Decided (R-218, operator, 2026-11-19: "A: my own tap"): yes, `TheArctesian/homebrew-anima`.** The text before the decision: The tap is the Marketing Bot's word, not the operator's. A tap needs no review and the operator controls it. Homebrew's own repository needs a notable project. Recommendation: yes, the operator's tap first, and no request to Homebrew's own repository until the operator asks for it. |
| OD-27 | Can a released application install a lower version with no question (Section 3.9 "Rollback", UPD-003, BLD-069; defect DEF-001) | **Open.** `allowDowngrades` is true so that the operator can go back by a change of the feed (BLD-069). With it, each installed application installs each version of the feed that is different from its own, also a lower one, with no question, when the hub signed it. A trial bundle no longer checks the feed (UPD-001). The choices for a released application: (A) no change; (B) a lower version is installed only when the feed marks it as a rollback; (C) a lower version needs a yes of the person. Recommendation: (B). An old signed version with a known weakness is then not installed by a wrong feed alone. |
| OD-28 | Alerts on devices (monitoring sweep of 2026-11-28, vault note "Ideas from Monitoring", ideas 1, 2 and 23). Do you approve the metric alerts (NOT-009), the device-offline notification (NOT-010) and the monitoring mode of a device (MW-005)? | **Decided (R-NEW-devicealerts):** yes to all three, and a new hub starts with three default metric rules that have no channel (NOT-009). The row said, 2026-11-28: Recommendation: yes. Metric alerts are in 8 of the 15 tools that the sweep read, and a device-offline alert is in 5. NOT-010 adds a notification kind and keeps MET-018: a stale device is not a Down check. DEV-026 then lists the new problems (OD-41). |
| OD-29 | Do you approve flap control (CHK-015) and the connectivity gate (CHK-020)? | **Decided (R-NEW-flapgate):** CHK-015 as written; CHK-020 reworded: the gate holds only checks of a public or VPN address, a held result does not change the count of failures, and the source note is corrected. The row said, 2026-11-28: Recommendation: yes. A check that changes often then sends one notice and not many, and a hub that loses its way out does not send a Down for each check. |
| OD-30 | Do you approve the outage record with an acknowledge (CHK-016)? | **Decided (R-NEW-outagerecord):** yes, as written. The task settles the link from a sent notification to its outage, the retention of outages and who may acknowledge. The row said, 2026-11-28: Recommendation: yes. It is not an incident of a status page (OBS-015), and the hub never publishes it. The acknowledge from a phone is MOB-046 (OD-M12 of [mobile-plan.md](../plans/mobile-plan.md)). |
| OD-31 | Which changes of push checks: (A) the signals start, fail, log, exit code and run identifier on the current URL (CHK-017); (B) A, and a push key for each device with job names and a check made by the first ping (CHK-018); (C) none? | **Decided (R-NEW-pushsignals):** CHK-017 with three details: a longer body is kept to its first 10,000 bytes and not refused, a started run that does not finish in time is Down at once, and `rid` is a UUID. CHK-018 is not taken. The row said, 2026-11-28: Recommendation: (A). CHK-018 puts many checks behind one secret, so the token rules of LOG-007 need a new review first. |
| OD-32 | Which tools for checks: (A) test once (CHK-021), copy (CHK-022) and the page of all checks (CHK-023) now, and the checks document (CHK-024) later; (B) all four; (C) none? | **Decided (R-NEW-checktools):** (B), all four, as written. The task settles the secrets of a check in a test from MCP, in a copy to a different device and in an applied document, and the overlap of CHK-024 with S10. The row said, 2026-11-28: Recommendation: (A). CHK-024 overlaps the export of S10 of the one-click plan, and its document must not hold a secret (MCP-004). |
| OD-33 | Which new readings: (A) pressure (MET-033), container series (MET-034), drive identity (MET-035) and clock offset (MET-036) now, and inodes and folders (MET-037), values in a container (MET-038) and values from a file (MET-039) later; (B) all seven; (C) none? Each changes K8 (CON-001). | **Open.** Recommendation: (A). Pressure and container values are each in 6 of the 15 tools. MET-035 must come before the drive health of HWH-001, so that a drive keeps one key. |
| OD-34 | Which chart changes: (A) long ranges (MET-040), zoom (MET-041), the response chart (DEV-029) and the heartbeat detail (DEV-030) now, and the live chart (MET-042) later; (B) all five; (C) none? | **Open.** Recommendation: (A). MET-040 changes MET-003 and uses aggregates that the hub keeps already. DEV-029 needs new columns (K2). MET-042 needs a signal from the hub to the daemon that MET-013 does not permit. |
| OD-35 | Do you approve the changes of notifications for a phone: a priority for each kind (NOT-011), the link to the check (NOT-012), quiet hours (NOT-013) and the values in the text (NOT-014)? | **Decided (R-NEW-phonenotify, operator, 2026-11-28: "B"):** NOT-011 to NOT-014 are approved with four conditions: the link is built from the public origin of the hub and the identifiers of the device and the check only, with no token, no value for tracking and no host of a redirect; the link goes on ntfy only, and the Apprise rule of `encode.rs:12-14` stays; NOT-011 gives each kind a priority; with CHK-025, quiet hours do not hold a Critical Down. K1 changes under CON-001. |
| OD-36 | Do you approve the delivery changes: the body for agents (NOT-015), the delivery rules (NOT-016), the resend back-off (NOT-017), signed webhooks (NOT-019) and the text of what to do (NOT-020)? | **Decided (R-NEW-delivery):** NOT-015, NOT-017 and NOT-020 as written, with the source note of NOT-017 corrected; NOT-016 with its limit only on the channels that reach a person, not on webhooks; NOT-019 joined to NOT-022, whose form OD-NOT1 decides. The row said, 2026-11-28: Recommendation: yes. NOT-015 and NOT-020 let an agent act on an alert without a second read, and NOT-019 lets a receiver prove that a call came from the hub. |
| OD-37 | Do you approve the integrations: device metrics on `/metrics` (INT-005), request limits for API keys (INT-006) and the outside ping of the hub (INT-007)? | **Decided (R-NEW-integrations):** yes to all three, as written. INT-006 limits each API key and the whole API; an agent that runs `anima mcp` under a sign-in of the command line meets only the limit of the whole API. The row said, 2026-11-28: Recommendation: yes. INT-006 limits the keys of AI agents (INT-003). INT-007 is the only way to know that a hub stopped when nobody looks at it. |
| OD-38 | Do you approve the health of the monitoring itself: the age of the last report and the readers that failed (MET-043), the banner (NOT-018) and the published footprint of the daemon (MET-044)? | **Decided (R-NEW-monitorhealth):** MET-043 as written (it changes K1 and K8); NOT-018 reads the time of the scheduler's last finished run when it is read; MET-044 publishes the daemon's own readings for each minor version in place of a measurement of one hour at each release. The row said, 2026-11-28: Recommendation: yes. Today a stopped scheduler or a failing channel shows nothing, and the specification gives no figure for the daemon. |
| OD-39 | Do you plan checks that run from a device that you select (ICMP, TCP, HTTP, DNS), with a result for each place and a rule of any, all or at least N (sweep idea 37)? It changes MET-020: the daemon connects only to the hub. It is against the answer of OD-WDG-13 (R-162: the hub already has checks for other addresses), and R-160 keeps the fixed work types of the daemon. Choices: (A) not now; (B) yes, as a work type of the work route of [jobs.md](../proposals/jobs.md), after the work route is built. | **Decided (R-NEW-probesnotnow, operator, 2026-11-28: "A"):** not now. MET-020, R-160 and R-162 do not change, and sweep idea 37 stays an idea with no requirement. Corrected 2026-11-28: six of the 15 tools have it (Beszel, Nezha, Peekaping, OpenStatus, Komari, Checkmate, which uses a service of a third party), and two have it only as a request (Uptime Kuma, Gatus); the work route exists in part (K10 is accepted, R-209; `POST /work/v1/claim` is on `dev`), and its general claim loop and isolation are not built (W4, W5 of projects-and-builds-plan.md). Sources for later: Peekaping `apps/server/internal/modules/ingester/service.go:111-158` at `0xfurai/peekaping@93e8c86` (MIT) for the rules; Beszel `agent/network_monitor.go:13-80` at `henrygd/beszel@9305992` (MIT) for the probes that the hub gives to the agent. A different way, a probe through the SSH link of a device (sweep bet gatus-08), is not designed. |
| OD-40 | MET-021 and NOT-008 (R-115) are approved and not built. Do you change MET-021, before the build, to the method of Pulse: hourly medians of 7 days, at least 12 hours of data over at least 24 hours, a forecast only when the line of the whole time and the line of its last half both rise, and a confidence of at least 0.80? And do you add a fast rule for a disk that fills in hours: the rate of the last hour, with a notification when the disk is full in less than 8 hours? | **Decided (R-NEW-diskforecast, operator, 2026-11-28: "The same, with three details written into MET-021"):** MET-021 changes to the method of Pulse, in bytes, with a minimum rate in bytes and "unknown is not recovery"; NOT-008 gets the fast rule (less than 8 hours to full, from the rate of the last hour), which starts again only above 48 hours. Sources: Pulse `internal/alerts/capacity_forecast.go:15-158` at `rcourtman/Pulse@e6d4b3a` (MIT, port with the notice); Netdata `src/health/health.d/disks.conf:52-81` at `netdata/netdata@8939dfd3` (GPL-3.0-or-later, idea only). |
| OD-41 | DEV-026 (R-115) is approved and not built. Do you change it to: one word for the state of each problem (attention, critical, stale, unknown); stale never shown as healthy; the first reason explains the state; at most 30 problems, then a count of the others? And do you add the metric alerts (NOT-009), device offline (NOT-010), flapping (CHK-015) and the drive problems of HWH-004 when each is approved? | **Decided (R-NEW-needsattention, operator, 2026-11-28: "Lets do C"):** the rules of the row in the words of the page: Down, Warning, Degraded and Unknown of DEV-006, and Stale, with a mapping for each problem in DEV-026; stale and unknown never shown as fine; the first reason explains the state; the hub computes the list one time for the client, the `anima` command and `anima_fleet_overview`, with at most 30 problems and the counts. NOT-009, NOT-010, CHK-015 and HWH-004 join when each is approved. K1 changes under CON-001. Source: Pulse `internal/unifiedresources/health.go:10-60` and `internal/api/state_summary.go:36-55` at `rcourtman/Pulse@e6d4b3a` (MIT, copy with the notice). |
| OD-42 | Which facts of a device: (A) the listening ports with "Add a check" (DEV-031) now, and the machine cost (DEV-032) later; (B) both; (C) none? | **Open.** Recommendation: (A). Agents leave development servers that listen, and R-115 already lists read-only service discovery for later. |
| OD-NOT1 | The signature of webhooks (NOT-022): Standard Webhooks, or the form of Tailscale (`t=<ts>,v1=<hex>` over `timestamp.body`)? Proposed by the mesh VPN sweep of 2026-11-28; not ruled. | **Decided (R-NEW-webhooksign):** Standard Webhooks, as NOT-022 writes it; `webhook-id` is the identifier of the queued notification. The row said, 2026-11-28: NOT-019 (two headers: a time and an HMAC of the time and the body, the form of Pulse and Peekaping) is joined to this row by R-NEW-delivery. Recommendation: Standard Webhooks. It is an open form with verifiers in many languages, its `webhook-id` lets a receiver drop a retry, and two signatures let the operator roll the secret. The work is the same for both: the hub already uses the `hmac` crate (TOTP). The note "Ideas from Omnara" of the business vault proposes the same (omnara-17). |
| OD-43 | Do you approve CLI-005 (a web application manifest with no service worker) and API-011 (a gate against the schema of the released applications)? From the all-in-one sweep of 2026-11-28. | **Open.** Recommendation: yes. CLI-005 gives a hosted hub an icon on the home screen before the store applications ship. API-011 stops a hub change that strands an installed application. |
| OD-44 | Do you approve SEC-012 (change the hub key with no down time, and a check of the key of each value)? From the all-in-one sweep of 2026-11-28. | **Open.** Recommendation: yes. The rows already keep a key identifier, so the change is a command and a check. |
| OD-45 | Do you approve UI-033 (confirmation tiers that the hub keeps) and UI-035 (CSV export that blocks formulas)? From the all-in-one sweep of 2026-11-28. | **Open.** Recommendation: yes. UI-033 first: it keeps the questions few and the rule the same for a person and for an agent. |
| OD-46 | Translations (UI-034): step 1 now, or both steps later? From the all-in-one sweep of 2026-11-28. | **Open.** Recommendation: step 1 now, step 2 later. The catalogue and its test cost little while the client is small; a translation needs a person who reads each language. |
| OD-47 | Do you approve DEV-033 and DEV-034 (bulk select, and bulk actions that run no command)? From the all-in-one sweep of 2026-11-28. | **Open.** Recommendation: yes. It is the most common gap in the sweep (11 of 20 tools) and needs no ruling on commands. |
| OD-48 | Do you approve DEV-035 (views of the device list) and DEV-036 (smart tags)? From the all-in-one sweep of 2026-11-28. | **Open.** Recommendation: yes, DEV-035 first. DEV-036 also gives the device set of an agent key. |
| OD-49 | Do you approve DEV-037 (a first-run checklist) and DEV-038 (a note on each device)? From the all-in-one sweep of 2026-11-28. | **Decided (R-NEW-firstrunnote, operator, 2026-11-28: "A"):** DEV-037 (the first-run checklist) and DEV-038 (a note on each device) are approved as written. DEV-037 moves the "later" item of R-115 into this specification; R-057 does not change. The note changes K1 and K2 under CON-001. OD-47 (DEV-034) and OD-CMD3 (MCP-046) are not decided by this ruling. |
| OD-50 | Do you approve RA-051 (saved commands, typed with no Enter) and RA-052 (broadcast typing by a person)? From the all-in-one sweep of 2026-11-28. | **Open.** Recommendation: yes, after a design check of both against MET-020 and MCP-006: a person types and presses Enter, and no tool can use them. |
| OD-51 | Do you approve RA-053 (the hub types the stored password at a password prompt), built only after the security review of session input? From the all-in-one sweep of 2026-11-28. | **Decided (R-NEW-sudopassword, operator, 2026-12-02: "d"):** yes, as changed. Only for a device whose stored credential is a password; the prompt is only a hint and the hub types only after a tap; the first tap in a session asks for a confirmation that names the device and the risk of a different reader; the security review of session input is written in security-findings.md before the build; the hub call is a K1 change with its ruling (CON-001); no command and no MCP tool, with the reason (CMD-030); the audit line names the device, the session and the person. The row said, 2026-11-28: Recommendation: yes, after the review. The secret stays in the hub (SEC-005). |
| OD-52 | Do you approve RA-054 (automatic reconnect) and RA-055 (resumable transfers)? From the all-in-one sweep of 2026-11-28. | **Decided (R-NEW-autoreconnect, operator, 2026-12-02: "d"):** RA-054 is approved as changed: the reasons that can be retried and those that cannot are named by `SessionEndReason`, with the idle end and a refused token excluded; a refusal for the session limit is tried again until the old session ends; at most 10 tries, then the button of RA-007; a phone waits for the link to be Up; one back-off helper with the hub socket; only `reconnectDelay` of Termix is copied. RA-055 is not approved: it is rewritten and asked again when RA-038 is built, with the hold of the partial file as an amendment of RA-038, the messages of K4 Section 9 under CON-001, and the hash of each part as Anima's design. The row said, 2026-11-28: Recommendation: yes. Phones drop connections often. |
| OD-53 | Do you approve WEB-012 (the table of known services)? From the all-in-one sweep of 2026-11-28. | **Open.** Recommendation: yes, after DEV-031 of the monitoring sweep gives the list of ports. |
| OD-54 | Do you approve CHK-025 (a Critical mark on a check, with its own channels and the highest priority)? From the all-in-one sweep of 2026-11-28. | **Decided (R-NEW-critical):** yes, as written: a set of channels for critical alerts, at the highest priority of each. On the Anima.ing relay the text of what to do goes in the sealed part (MOB-070). The row said, 2026-11-28: Recommendation: yes, with NOT-020 of the monitoring sweep. |
| OD-55 | Do you approve CHK-026 (sign-ins on a device, against the expected addresses) and NOT-021 (a notification for a change that helps a take-over)? From the all-in-one sweep of 2026-11-28. | **Decided (R-NEW-signinalerts):** yes, both as written. The task of CHK-026 names how the daemon reads the SSH sign-ins on each supported system and changes its unit. The row said, 2026-11-28: Recommendation: yes for NOT-021 now. CHK-026 reads the logs of the system, so do it after a privacy check of the fields that leave the machine. |
| OD-56 | Do you approve MET-045 (watch only, set at the machine), MET-046 (the daemon reports the host keys) and MET-047 (a push when the daemon stops in order)? From the all-in-one sweep of 2026-11-28. | **Open.** Recommendation: yes. Each is small and makes a promise that the hub can prove. |
| OD-57 | Do you approve DEV-039 (a change report between snapshots, and its MCP read)? From the all-in-one sweep of 2026-11-28. | **Open.** Recommendation: yes, after the fixed reads of DEV-031 exist. "What moved since last time" is the first question of an incident. |
| OD-58 | Do you approve INT-008 (a JSON status with a token that reads only it)? From the all-in-one sweep of 2026-11-28. | **Decided (R-NEW-statuskey):** yes, with the token as an API key of a new scope, STATUS, that reads only the status: one key for each dashboard, revoked alone, under the limit of INT-006 and the notification of NOT-021. The row said, 2026-11-28: Recommendation: yes. Today a dashboard needs a key that reads all of GraphQL. |
| OD-59 | Do you approve INT-009 (an API key that works only from listed networks)? From the all-in-one sweep of 2026-11-28. | **Decided (R-NEW-keynetworks):** yes, on the check of NET-002: the TCP peer, never a header; the list set when the key is made; a refusal audited at most once a minute for each key and address; the VPN nodes offered in the form. The row said, 2026-11-28: Recommendation: yes. Anima owns the VPN, so the VPN address of the agent machine is a natural limit. |
| OD-60 | Do you approve SET-007 (settings history with a restore that can be undone, and a second step for security settings)? From the all-in-one sweep of 2026-11-28. | **Open.** Recommendation: yes. It answers "what did the agent change, and undo it". |
| OD-61 | Does the daemon keep its computer awake while agents work (AWK-009 to AWK-013, Section 3.13) | **Decided (R-NEW-agentawake, operator, 2026-11-28: "A"):** the daemon holds idle sleep while a thread that it runs is Starting or Working, the default is "On mains power", and it releases 2 minutes after the last turn (AWK-009 to AWK-013). MET-002 gets the exception for this hold; K8 and K1 change under CON-001. A thread in "Needs you" keeps nothing awake. |
| OD-62 | Does the tray item of the desktop application show the thread counts and the highest limit (CLI-006, CLI-007, Section 3.3) | **Open.** The text is from the agent multiplexer sweep of 2026-11-28. The count on the dock is not in this decision: it is slice C7 of [agent-threads.md](../proposals/agent-threads.md) (THR-061, THR-215), and CLI-008 is withdrawn. Yes: the tray item shows the counts of "Needs you" and Working, with the same count as the dock of C7, and the highest limit of each account. No: the tray item keeps only the Stay awake lines, and the counts stay in the navigation (THR-057) and on the dock (C7). Recommendation: yes. The client already has the states and the limits, so no change of the hub is necessary. |
| OD-63 | Does the restart for an update say what it stops, and does the shell have a recovery page (UPD-013, UPD-014, Section 3.9) | **Decided (R-NEW-updatesafety, operator, 2026-12-02: "D"):** both, with fixes. The banner of UPD-013 takes its list from the exit rule of the desktop shell: the live sessions open in this window (all of them when this computer runs the hub, which stops), a build step that runs, the device link of this computer and a remote desktop that the Mac hosts; agent threads continue. The page of UPD-014 shows when a start does not finish in a set time or after a set number of failed starts, and the shell itself checks for an update there. The row said, 2026-11-28: the choices (A) both, (B) UPD-013 only, (C) neither. Recommendation: (A). UPD-013 uses only data that the client has. UPD-014 is the only path back when an update breaks the start of the window. |
| OD-64 | Does UPD-003 change so that the app installs a downloaded update only at the restart or at the quit (Section 3.9) | **Decided (R-NEW-updateatrestart, operator, 2026-11-28: "B"):** the app downloads an update without a prompt and installs it only when the person selects "Restart to update" or quits the app; the desktop shell does the install at the quit. UPD-003, the text of the banner of UPD-004 ("ready", not "installed") and UPD-005 change. Whether tauri-apps/tauri#13047 affects the Tauri version of Anima.ing stays not verified. |
| OD-65 | Does `anima-daemon doctor` get an agent section (MET-048, Section 6.6) | **Open.** The text is from the agent multiplexer sweep of 2026-11-28. Yes: the doctor prints a line for Claude Code, Codex, `git` and `gh`, and has `--json`. No: MET-023 stays as it is. Recommendation: yes. MET-023 is not built yet, so the section can be built with it, and each part reuses a probe or a check that exists. An action "Update" of an agent program is not in MET-048: it changes the device (MET-002). |
| OD-66 | Does the client get a connection troubleshooter (RA-056 to RA-059, Section 6.3.5) | **Decided (R-NEW-troubleshooter, operator, 2026-12-02: "d"):** yes, as changed. The next steps reuse the codes of CMD-039 and the reasons of LNK-018 and LNK-019, and a row never shows text that the hub or the device sent; hop 1 takes the states of MOB-058 on a phone and of LNK-028 on a desktop with the link, and the relay of HMD-083 is Unknown until it is built; a live hop 4 is a mutation refused to an API key, run by the client with a login or a browser token and by the command only with a login token, and the MCP tool reads hop 4 from the last check or session; the sign-in that a live hop 4 leaves in the log of the device is accepted; the report gives the versions of the client, the hub, the daemon and `anima-link`, is made only from fixed values, and its redaction copies VS Code's function (MIT) with Anima's own patterns for user names, keys and addresses; the citations are corrected; one ruling on K1 (CON-001) covers the result, the call of hop 4 and the version of the hub. The row said, 2026-11-28: The text is from the agent multiplexer sweep of 2026-11-28. The choices: (A) yes, as written, with the hub API, the command and an MCP read tool; (B) yes, but only the rows that the client can test itself (hop 1), with no change of the hub; (C) no. Recommendation: (A). Only the hub can test hops 2 to 4, and CMD-030 puts the hub API first. The new fields change K1, which needs a ruling (CON-001). |
| OD-67 | Does the design specification own the copies of one disk image (MET-049, Section 6.6) | **Open.** The text is from the agent multiplexer sweep of 2026-11-28. MET-012 (enrolment) is in this specification, so the mark of a machine goes beside it. Yes: MET-049 as written, with a change of K8 by a ruling (CON-001). No: a copy of an enrolled image keeps pushing as the same device. Recommendation: yes. A copy of a cloud image or of an Anima OS image is the common case, and it gives two machines with one token. |
| OD-68 | Does a client that is older than its hub show a clear state (UPD-015, UPD-016, Section 3.9; CMD-042 of [cli-mcp-plan.md](../plans/cli-mcp-plan.md) for `anima`) | **Decided (R-NEW-oldclient, operator, 2026-12-02: "d"):** all three, with fixes. UPD-016 compares the build of the page with `/_app/version.json` that the hub serves, and the build has the version of the release; a reload by SvelteKit only on a navigation that the person started; a client below the lowest version says "Update required", not "Update the hub"; CMD-042 says when `anima` reads the lowest version; UPD-015 and CMD-042 wait for ROL-061 and its ruling on K1. The row said, 2026-11-28: The text is from the agent multiplexer sweep of 2026-11-28. UPD-015 and CMD-042 need the hub field of ROL-061 (OD-ROL-19 of [daemon-and-hub-update-plan.md](../plans/daemon-and-hub-update-plan.md)). The choices: (A) UPD-015, UPD-016 and CMD-042; (B) UPD-015 and CMD-042 only; (C) none. Recommendation: (A). A client below the lowest version then shows one state in place of errors, and an open web page tells the person that the hub changed without the loss of typed text. |
| OD-69 | Do you approve RA-060 (more triggers for the automatic reconnect of RA-054) and RA-061 (release of held keys)? From the remote access sweep of 2026-11-28. | **Decided (R-NEW-reconnectkeys, operator, 2026-12-02: "d"):** yes to both, as changed. RA-060: a trigger starts the next try of RA-054 at once, within its limit and rules; on a phone the trigger is the link Up of MOB-058, not the `online` event of the browser; the last frame is a copy in memory; selkies and OpenScreens are ideas. RA-061: the relay of the hub records the keys and buttons that are down, for either gateway, and releases them before it closes the connection to the gateway (a change of K4 with its ruling, CON-001); the release when the input moves waits for RA-078; "a gap in the input" is a reconnect or a return to the front; Wolf and neko are cited by file as ideas; whether servers keep a key down stays not verified. MOB-091 does not make it urgent: a latch on the phone sends whole chords. The row said, 2026-11-28: Recommendation: yes, RA-061 first: it is small, and a latched key on a phone (MOB-091) makes it urgent. RA-060 needs RA-054 (OD-52); it adds the triggers, the last picture and no replay of input. |
| OD-70 | Do you approve RA-062 (UTF-8 clipboard over VNC), RA-063 (type the clipboard as keys) and RA-064 (keyboard layouts on RDP, by `server-layout`)? From the remote access sweep of 2026-11-28. | **Open.** Recommendation: yes. Accents, CJK and emoji arrive as "?" today, and paste fails at a sign-in screen. RA-064 does not change K4. |
| OD-71 | Do you approve RA-065: the Command key goes to a Mac device, and a swap of Command to Ctrl for other devices? It changes the built choice that keeps Meta and Super on the operator's computer, for Macs only. From the remote access sweep of 2026-11-28. | **Decided (R-NEW-commandkey, operator, 2026-11-28: "yeah A2"):** RA-065 is approved as corrected: to an Apple server, Command goes as Super and Option as Meta (DEF-018); Cmd+V with paste on, Cmd+Q, Cmd+W, Cmd+Tab and the shortcuts of Anima.ing stay with the operator; the swap to Ctrl is off by default for Windows and Linux; it is built with DEF-018 and then checked on a Mac. |
| OD-72 | Do you approve RA-066: use guacamole-common-js 1.6.1 when Apache releases it? It needs a ruling that changes R-045 and R-046. From the remote access sweep of 2026-11-28. | **Decided (R-NEW-guacbump, operator, 2026-11-28: "Lets go with A but I do like E is there a way to merge those 2", then "yes" to the merged form):** A and E together. Until 1.6.1 is released, Anima.ing makes the Mac key corrections itself on 1.5.5 (RA-065, DEF-018), and its map also takes the Option key of 1.6.1 (`Hyper_L`); when Apache publishes a signed 1.6.1, it is vendored under R-045 with the test of R-046 and checked on a Mac; after the move, each map that 1.6.1 does itself is removed. R-045 and R-046 change only for the version. |
| OD-73 | Do you approve RA-067 (session quality in the toolbar), RA-068 (sharpen when still) and RA-069 (quality presets)? From the remote access sweep of 2026-11-28. | **Decided (R-NEW-sessionmetrics, operator, 2026-12-02: "d"):** yes to all three, as changed, RA-067 first because CMD-043 and MCP-057 wait for it. RA-067 names the source of each number (the client's tunnel `ping`, the `sync` answers in Anima's gateway with Unknown on guacd, LNK-019 for a link device, the client for frames and bytes) and the changes of K4 and K1 under one ruling (CON-001). RA-068 is for Anima's gateway and areas sent as JPEG only, with a timer path, off in the Low preset. RA-069 is a K1 field with its command and MCP tool, builds the RDP flags of Section 6.3.2, changes during a session on Anima's gateway through a new K4 instruction, and at the next session on guacd. The row said, 2026-11-28: Recommendation: yes, RA-068 first (small, Apache-2.0 Rust), then RA-067: it answers "network or device?" for each slow session. |
| OD-74 | Do you approve RA-070 (notices in an open session), RA-071 (pointer and scroll settings), RA-072 (drop to upload) and RA-073 (a grid of sessions)? From the remote access sweep of 2026-11-28. | **Decided (R-NEW-sessionview, operator, 2026-12-02: "d"):** RA-070, RA-071 and RA-073 are approved as changed, RA-070 first because MRDP-006 waits for it; RA-072 is not approved. RA-070 shows only states that a real source reports, in fixed text, with the path from the Mac host ruled under CON-001 and one new end reason for MRDP-006. RA-071's settings stay in each client, with the reason for no command or tool in cli-mcp-plan.md; back and forward are for RDP and wait for GUACAMOLE-2350 and the gateways. RA-072 moves to the remote file drop of agent-tools-as-extensions.md Section 6.12 and is asked again there. RA-073 shows tiles only for this client's sessions, with fewer frames from a later answer to `sync`. The row said, 2026-11-28: Recommendation: yes, RA-070 first: a black screen with a reason is the cheapest support correction. |
| OD-75 | Do you approve RA-074 (the lines and the button for the operator's own client)? From the remote access sweep of 2026-11-28. | **Decided (R-NEW-ownclient, operator, 2026-12-02: "d"):** yes, as changed. The lines with Copy now, from K1 fields, with no secret, with the pinned fingerprint beside each line and the words on trust; the lines say when they work; the button opens the device's own address only where the client can reach it; the forward of AXT-084 for a device it cannot reach comes after AX40, AX42 and AX46, not after AX44; the page says that such a connection is not recorded; Warpgate is an idea. The row said, 2026-11-28: Recommendation: yes, after task AX44. It fills the gaps of sound, drive and many monitors with no build of them. |
| OD-76 | Do you approve RA-075 (Wake-on-LAN with the MAC address from the daemon) and RA-076 (gateway tests against real servers)? From the remote access sweep of 2026-11-28. | **Decided (R-NEW-wakeandtests, operator, 2026-12-02: "d"):** yes to both, as changed, RA-076 first. RA-076: Warpgate's xrdp and TigerVNC images and OpenScreens' lab for x11vnc, wayvnc and the TigerVNC set-ups, copied with their notices; pinned images in a CI job of its own; the slow link through a proxy of the test; what the tests prove stated, with RA-062 and RA-064 only if OD-70 approves them; R7 corrected. RA-075: the MAC addresses as a new field of K8 under its ruling, kept out of logs; the hub fills an empty field only, from the wired interface of the default route; the relay's fan-out as fixed commands after a read of its interfaces; MeshCentral by file and the fan-out credited to Moonlight, as ideas. The row said, 2026-11-28: Recommendation: yes, RA-076 first: it proves RA-061, RA-062, RA-064 and RA-068 against servers that people use. |
| OD-77 | Do you approve RA-077 (a short-lived SSH certificate for each session, as an option)? From the remote access sweep of 2026-11-28. | **Decided (R-NEW-sshcert, operator, 2026-12-02: "d"):** yes, as changed, as an option for each device, first for one-click devices. Each certificate opens one device (a principal for that device, `source-address`, no forwarding) for at most 5 minutes with a margin for clock skew; when the option is on, every SSH connection of the hub to the device uses one; the key ID names the operator and the session or the job; a security review in security-findings.md settles the custody, the rotation and the revocation before the build; the changes of K1 and K4 Section 8.2 are under one ruling (CON-001); Warpgate's checks are ported. The row said, 2026-11-28: Recommendation: yes, as an option for each device, after the security review of the signing key. The stored key stays the default, because the device needs one change of its `sshd` configuration. |
| OD-78 | Do you approve RA-078 (the gateway keeps a desktop session for 60 s after the client drops)? It changes K4 (CON-001). From the remote access sweep of 2026-11-28. | **Decided (R-NEW-desktophold, operator, 2026-12-02: "d"):** not approved now. The text is corrected and asked again when RA-054 and RA-060 are built and the count is in: the count of new sessions of the same operator to the same device within 60 s of an end comes from the session table, with no new code; the rules that a hold changes are K4 Sections 4 and 5, RA-007 and RA-036, not THR-162 and RA-037; K1 changes as well as K4; a close with no `disconnect` is a drop; only the same operator comes back; on a Mac the hold is 30 s, so MRDP-009 locks on time; Anima's gateway only. The row said, 2026-11-28: Recommendation: not now. First build RA-060, and measure how often a phone comes back within 60 s. Terminals get this from the holder of R-432. |
| OD-79 | Do you approve RA-079 to RA-082 (RDP: the device's own sign-in screen, an audit line for the sign-in, the graphics pipeline, many monitors)? From the remote access sweep of 2026-11-28. | **Open.** Recommendation: yes for RA-081 and RA-082; RA-079 and RA-080 after the security review of the RDP sign-in. |
| OD-80 | Do you approve RA-083 (RSA-AES sign-in for VNC) and RA-084 (the protocol of Apple's Screen Sharing)? From the remote access sweep of 2026-11-28. | **Open.** Recommendation: yes for RA-083: it is the default of Raspberry Pi OS and wayvnc. RA-084 later: it is large and not tested. |
| OD-81 | Do you approve RA-085 (a yes on the phone for each new session), RA-086 (a "Not shared" switch on the device) and RA-087 (a notification when a session starts or ends)? From the remote access sweep of 2026-11-28. | **Open.** Recommendation: yes for RA-086 and RA-087. RA-085 as an option for each device, off by default. |
| OD-82 | Do you approve INT-010 (lock one key or sign-in, with a message and an end time)? From the remote access sweep of 2026-11-28. | **Decided (R-NEW-identitylock):** yes, on an API key or a sign-in of the command line (no "agent grant"); the lock also ends the running work of that identity; a refusal audited at most once a minute; set and removed only by the login of a person. The row said, 2026-11-28: Recommendation: yes. It stops one agent at once, with no revoke of its key. |
| OD-83 | Do you approve NET-007 (the hub announces itself with mDNS on its local network, with public facts only, and the client shows it as "Found on this network")? From the all-in-one sweep of 2026-11-28 (idea umbrel-14). | **Decided (R-NEW-mdnshub, operator, 2026-12-02: "D"):** yes, as changed, and built only when a hub listens on a private address of its local network. The announcement is off by default and gives only the listen address; the facts come from a new read with no sign-in (CON-001, an exception to SEC-002) and include the fingerprint of the certificate; the client connects with the name in the certificate and opens the sign-in only for a hub that passed the check. Anima OS announces through Avahi. "Found on this network" is on the page behind "Join a hub", with a mockup change. On iOS the two keys are added and the browse starts after a tap. The row said, 2026-11-28: Recommendation: yes, but later, with the local hub of the one-click install. NET-005 already permits mDNS as a fallback on the local network. It does not help a hub that Anima.ing hosts, which is the default first run ([hosted-mode.md](../proposals/hosted-mode.md)), or a hub at a different site. For a local hub on a spare computer, the phone finds the hub with no typed address, and the invite stays the step of trust. |

## 12. Code quality (CUPID)

Anima uses the CUPID properties for code quality: Composable, Unix philosophy, Predictable, Idiomatic and Domain-based (https://cupid.dev/properties/). A property is a direction, not a rule. The numeric limits in Section 12.2 show where to look. They do not decide the fix. Do not make a change only to satisfy a number.

### 12.1 The five properties in Anima

| Property | Question | Anima examples |
| --- | --- | --- |
| Composable | Can a caller use this unit from its name and signature only, without many dependencies? | The Guacamole protocol code is a library with no I/O (`crates/guac-protocol`). A check type takes a probe result and gives a status. It does not read the database. |
| Unix philosophy | Can you state the purpose of the unit in one sentence without "and"? | The check scheduler schedules. It does not probe, store or notify. Those are separate stages. |
| Predictable | Does it do what its name says, each time? Can you see why it failed? | Maintenance window evaluation is a pure function that receives the current time. Errors are typed. Logs are at the I/O boundaries (LOG-001). |
| Idiomatic | Does it read like good code in the language, and like the code next to it? | Rust: rustfmt and Clippy `pedantic`. TypeScript and Svelte: typescript-eslint `strict` and Svelte 5 runes. One GraphQL client, one spring helper, one error type for each domain. |
| Domain-based | Would an operator recognise the names and the folders? | Folders are `devices/`, `checks/`, `sessions/`, `metrics/`. Types are `DeviceId`, `Fingerprint`, `Percent`, `Bytes`. |

- **CQ-001.** Each pull request must answer the review checklist in Section 12.4.
- **CQ-002.** Each finding in a review must name the property that it serves.
- **CQ-003.** Do not add an abstraction (an interface, a trait or a factory) that has only one implementation and one caller. This is surface area, not composability.
- **CQ-004.** Do not split code that always changes together, for example a type and its parser, or a component and its styles.

### 12.2 Measurable limits

| Signal | Property | Limit |
| --- | --- | --- |
| Code lines in a file (no blank lines, no comments) | U | 300 |
| Lines in a function | U | 60 |
| Parameters of a function | C | 4 (Rust: Clippy default 7 for `too_many_arguments`) |
| Cyclomatic complexity | U | 15 |
| Nesting depth | U | 4 |
| Files in a folder | D | 12 |
| Exports that no other module uses | C | 0 |
| Import cycles | C | 0 |
| Weak names in paths and types (see CQ-030) | D | 0 |
| Swallowed errors, `any`, unchecked casts, panics on input | P | 0 |
| Clock, random, environment or global reads in core modules | P | 0 |
| Suppressed lints without a reason | I | 0 |

- **CQ-010.** The gate script (`bun run gates`) must measure each signal in this table. It must fail when a new file or a changed file is more than a limit. Before each merge into `dev` the full list must pass in the workflow `gates` on machines of GitHub, for the branch as merged with `dev` (R-254, R-252). On the machine that makes the change a session runs the fast tier (`bun run gates:fast`), which runs the part of the list that the changed paths select; a change of code that is compiled or tested only on macOS must pass it on a Mac. `bun run gates` runs the full list on a machine and stays available. GitHub Actions runs gates and tests only in the workflow `gates` and in the gates job of the release workflow (R-190, R-253); it is otherwise only for deployment (R-005).
- **CQ-011.** The repository starts with an empty baseline file (`quality/baseline.json`). An entry records a file and its current value. An entry can only decrease. Do not add an entry by hand. Do not increase a value to make a change pass. Split the code.
- **CQ-012.** Generated files (tokens, GraphQL types, migrations) are not measured. List them in `quality/generated.txt`.
- **CQ-013.** Suppress a lint only with a reason. Rust: `#[expect(clippy::rule, reason = "...")]`. TypeScript: `// eslint-disable-next-line rule -- reason`.

### 12.3 Rules for the code

Composable and Predictable:

- **CQ-020.** Keep a pure core and put I/O at the edge. Core logic receives data and returns data. It does not read the database, the network, the clock, random values or environment variables.
- **CQ-021.** Pass time, randomness and configuration in as parameters. This applies to the check scheduler, maintenance windows, uptime calculation, aggregation and retention.
- **CQ-022.** Each Rust domain has a typed error (`thiserror`). The hub converts domain errors to GraphQL errors at the API boundary (API-010). Do not use `anyhow` in domain code.
- **CQ-023.** Use `unwrap` and `expect` only for an invariant that the code itself makes. The `expect` message must state the invariant. Never use them on input, environment or I/O.
- **CQ-024.** Do not swallow an error. Do not use `catch {}`, `let _ = result` or an empty `else` for an error.
- **CQ-025.** In TypeScript, do not use `any` or the non-null operator `!`. Parse unknown data at the boundary.
- **CQ-026.** Put logs and metrics at the I/O boundaries only: API requests, database calls, probes, gateway connections and VPN state.

Domain-based:

- **CQ-030.** Do not use these words in a file, folder or type name: `Manager`, `Service`, `Helper`, `Handler`, `Processor`, `Factory`, `Util`, `data`, `info`, `item`, `misc`, `common`. Do not make the folders `utils/`, `helpers/`, `common/`, `components/`, `services/` or `models/`.
- **CQ-031.** Use domain types for values that are easy to confuse: `DeviceId`, `CheckId`, `SessionId`, `SiteId`, `Percent`, `Bytes`, `Fingerprint`, `HostKey`, `Cidr`, `Upid`.
- **CQ-032.** Each domain owns its tables. Only the `store` module of a domain sends SQL to its tables. Other domains call the public functions of that domain.
- **CQ-033.** Each domain gives its GraphQL part (queries, mutations, subscriptions) in its own `graphql.rs`. The schema root only joins these parts.

Idiomatic:

- **CQ-040.** Rust: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` with `clippy::pedantic` in `[workspace.lints]`, and one module layout (`foo.rs` with `foo/`) enforced by `clippy::mod_module_files`.
- **CQ-041.** Rust visibility is private by default. Use `pub(crate)` for use between domains. Use `pub` only for the public interface of a library crate.
- **CQ-042.** Rust integration tests are in one crate for each binary (`tests/it/main.rs`) with modules that follow `src/`.
- **CQ-043.** TypeScript and Svelte: ESLint `recommended`, typescript-eslint `strict` and `stylistic`, eslint-plugin-svelte `recommended`, `svelte-check`. Use Svelte 5 runes. Use `$derived` for computed values. Use `$effect` only for real side effects.
- **CQ-044.** A route composes components. It does not contain logic. Logic (filters, sorts, formats, date calculation) goes in a `.ts` module next to the component.
- **CQ-045.** API access goes through one typed GraphQL client for each domain (`$lib/<domain>/api.ts`). Do not call `fetch` in components.
- **CQ-046.** Tests follow the `test-audit` rules. A test must test behaviour, not the structure of the code. If a move of code makes a test fail, the test is wrong.

### 12.4 Review checklist

- **C:** Does each export have a user outside its module? Can a caller use it from the signature only? Is I/O at the edge?
- **U:** Can you state the purpose of each new or changed unit in one sentence without "and"?
- **P:** Does each name tell the truth? Is the core deterministic? Do errors come back as typed results, with logs at the boundaries?
- **I:** Does it read like standard code in the language, and like the code next to it?
- **D:** Do the folder, file and type names come from the domain? Can a new developer find it?
- Did the change make a baseline file larger, or add a suppression without a reason?

### 12.5 Quality audits

- **CQ-050.** At the end of each phase, run the `code-quality` audit workflow on the repository, in audit mode. Apply only the items that the operator accepts. Each item is a separate branch and pull request.
- **CQ-051.** When you fix a failed limit, move code without a rewrite. Find the seam first: a domain concept, pure logic against I/O, a user interface section, or a pipeline stage.

## 13. Repository structure

The repository is a monorepo. The structure follows the domain (CQ-030), not technical layers. The user interface structure assumes SvelteKit (OD-1).

```text
anima/
├── AGENTS.md                  Agent and contributor rules (Section 12 summary)
├── CLAUDE.md                  Points to AGENTS.md
├── Cargo.toml                 Rust workspace, [workspace.lints] (CQ-040)
├── package.json               JavaScript workspace (bun)
├── contracts/                 Frozen interfaces for parallel work (implementation plan, Section 4)
├── docs/
│   ├── design-spec.md         This document
│   ├── implementation-plan.md Agent implementation plan
│   ├── programme/             Programme file and package plans
│   ├── decisions/             Architecture decision records, one file for each decision
│   ├── mockup/                Interactive mockup
│   └── research/              Research notes, motion audits (MV-007)
├── design/
│   └── tokens/                Design token source (TOK-001)
├── quality/
│   ├── baseline.json          Shrink-only baseline (CQ-011)
│   └── generated.txt          Generated files that are not measured (CQ-012)
├── crates/
│   ├── hub/                   The hub binary (anima-hub)
│   │   ├── src/
│   │   │   ├── main.rs        Start-up and wiring only
│   │   │   ├── schema.rs      GraphQL schema root: joins the domain parts (CQ-033)
│   │   │   └── fleet/         The device manager domains, grouped (REPO-E-001, OD-E5)
│   │   │       ├── access/        Login, tokens, API keys, permitted networks (NET-001)
│   │   │       ├── devices/       Device inventory, sites, tags
│   │   │       ├── checks/        Check types, scheduler, heartbeats, watchdog
│   │   │       ├── maintenance/   Maintenance windows (pure rules + store)
│   │   │       ├── metrics/       Collection (daemon ingest, SSH, GPU), aggregates, retention
│   │   │       ├── sessions/      Session start, tunnel, history
│   │   │       ├── credentials/   Encryption and storage of credentials
│   │   │       ├── web_interfaces/ Web interface records and suggestions
│   │   │       ├── events/        Event log and audit log
│   │   │       ├── builds/        Release queue, builders, leases, publishing (Section 3.10)
│   │   │       ├── notifications/ Channels and rules (Phase 3)
│   │   │       └── traffic/       DNS and flow data (Phase 6)
│   │   ├── migrations/        sqlx migrations
│   │   └── tests/it/          Integration tests (CQ-042)
│   ├── anima-cli/             The command line binary (anima) with the MCP server (anima mcp): one folder for each operator noun (Section 6.10)
│   ├── daemon/                 The metrics daemon binary (anima-daemon): enrolment, sampling, push, OS readers
│   ├── daemon-core/            Daemon logic with no I/O: parsers (MET-016), points, batching, buffer, wire types
│   ├── guac-protocol/         Guacamole protocol: parse and encode, no I/O
│   └── theme/                 Generated Rust tokens (terminal colour scheme)
├── link/                      The link program (anima-link, Go): one package for each operator noun (Section 4.1 delta, LNK)
├── apps/
│   ├── client/                SvelteKit user interface, used by desktop and web
│   │   └── src/
│   │       ├── routes/
│   │       │   ├── devices/           Devices page
│   │       │   ├── devices/[id]/      Device detail view
│   │       │   └── settings/          Settings page
│   │       ├── lib/
│   │       │   ├── devices/   Device card, table, filters, api.ts
│   │       │   ├── checks/    Heartbeat bar, check editor, api.ts
│   │       │   ├── metrics/   Metric bars, GPU panel
│   │       │   ├── sessions/  Session tabs: terminal, remote desktop, web view
│   │       │   ├── events/    Logs panel
│   │       │   ├── builds/    Builds view, builder loop, feed.ts, api.ts
│   │       │   ├── hub/       GraphQL connection, subscriptions, network status
│   │       │   ├── charts/    Chart primitives
│   │       │   ├── forms/     Form primitives and validation
│   │       │   ├── icons/     Nerd Font icon table (UI-016)
│   │       │   └── motion/    Springs, motion roles, reduced motion (MOT-041)
│   │       └── styles/        Generated tokens.css, fonts
│   └── desktop/
│       └── src-tauri/         Tauri shell: windows, key store, web views (WEB-004), builder steps, the `anima` link or launcher (INS-004)
└── deploy/
    ├── compose.yaml           Hub, gateway, PostgreSQL (DB-007 backup)
    ├── gateway/               guacd image with fonts (GW-001; RDP and VNC)
    └── headscale/             Headscale configuration and ACLs (VPN-004)
```

Each hub domain folder has the same shape. Add only the files that the domain needs:

| File | Content | I/O |
| --- | --- | --- |
| `<domain>.rs` | Public interface of the domain: types and functions that other domains can use | No |
| `model.rs` | Domain types | No |
| `rules.rs` (or a name for the concept, for example `schedule.rs`) | Pure logic | No |
| `store.rs` | SQL for the tables of the domain | Database |
| `graphql.rs` | Queries, mutations and subscriptions of the domain | API |
| `tests.rs` | Unit tests | No |

- **REPO-001.** A new domain is a new folder with a noun from the domain. Do not add a folder named for a technical layer at the top of `src/`.
- **REPO-002.** `crates/hub/src/main.rs` and `schema.rs` contain wiring only. They contain no business rules.
- **REPO-003.** The Tauri shell (`apps/desktop/src-tauri`) contains only functions that need the operating system: windows, the key store and web views. All other logic is in the hub or the client.
- **REPO-004.** A domain must not import the `store` module of a different domain (CQ-032). The gate script must check the import graph for this rule and for cycles.
- **REPO-005.** A folder with more than 12 files must be split into sub-domains, for example `checks/types/`. A Rust module file `name.rs` that has a folder `name/` belongs to that folder and does not count in its parent folder.

## 14. References

| Subject | Source |
| --- | --- |
| Guacamole connection parameters | https://guacamole.apache.org/doc/gug/configuring-guacamole.html |
| Guacamole protocol and handshake | https://guacamole.apache.org/doc/gug/guacamole-protocol.html |
| Guacamole recording and playback | https://guacamole.apache.org/doc/gug/recording-playback.html |
| Guacamole 1.6.0 release notes | https://guacamole.apache.org/releases/1.6.0/ |
| Uptime Kuma monitor types | https://github.com/louislam/uptime-kuma/tree/master/server/monitor-types |
| Uptime Kuma aggregate tables (uptime calculation) | https://github.com/louislam/uptime-kuma/pull/2750 |
| Uptime Kuma maintenance windows | https://github.com/louislam/uptime-kuma/blob/master/server/model/maintenance.js |
| Uptime Kuma v1 to v2 migration lessons | https://github.com/louislam/uptime-kuma/wiki/Migration-From-v1-To-v2 |
| Nerd Fonts (OpenDyslexic patched font, icon cheat sheet) | https://www.nerdfonts.com/ and https://github.com/ryanoasis/nerd-fonts/tree/master/patched-fonts/OpenDyslexic |
| CUPID properties | https://cupid.dev/properties/ |

Items that are not yet verified:

