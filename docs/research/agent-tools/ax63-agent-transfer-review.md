# AX63: security review of an agent-started file transfer

| Item | Value |
| --- | --- |
| Task | AX63 of [agent-tools-as-extensions.md](../../proposals/agent-tools-as-extensions.md), Section 10 |
| Version | 1.0 |
| Date | 2026-12-03 |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Status | Record. A review by a coding agent, not by a person. It adds no requirement and approves nothing. |
| Code read | `origin/dev` at `eea3ae897`, on Stephens-MacBook-Pro.local |

## Verdict

**Do not build AX64 from AXT-096 as it is written.** The exception for a "named agent" has no
caller that can use it (finding F1), and the inbox is not a boundary today (F2). Both need a
decision or a change of the text before a design.

## Findings

- **F1. No identity for the named agent.** AXT-096 says that an API key must not call `openFiles`
  or any new mutation of the section. An API key is the one token that has a name and the "made
  for agent" mark (INT-003, LOG-015, LOG-018). A login token with the header `Anima-Actor: agent`
  has no name, and the header is the caller's own statement (`access/actor.rs`: it can only raise
  a request to Agent). So no caller can be both "named" and allowed. A different identity is
  needed, for example the live agent thread whose socket peer the runner proves.
- **F2. The inbox is not enforced.** The files tunnel takes any absolute or relative path and
  gives it to SFTP (`sessions/files/protocol.rs`). The measurements in
  [AX51](ax51-remote-files.md) show what `..` and a symbolic link do. For a grant, the hub must
  build the path itself from one plain name, and must refuse an inbox that is not a real folder.
- **F3. An agent can already use the files tunnel with a login token.** `openFiles` and
  `startSession` require only `Authenticated`. The list of refused root fields applies to API
  keys only (`access/guard/refused.rs`). `anima mcp` has no tool for a transfer, but an agent
  that has a shell on a computer where `anima` is signed in with a login token can run
  `anima files put`. This exists today and is not part of the exception. The grant must not be
  described as the only way that an agent can move a file.
- **F4. "No bytes in the tool" leaves the source open.** A tool that takes a path must still read
  bytes from some place. If the source is a path on the computer of `anima mcp`, an agent can name
  a key file and send it to a device. The rule must also bound the source, not only the target.
- **F5. No size limit and no free-space check exist.** The upload message holds a `size` with no
  upper bound. RA-038 is not built.
- **F6. The audit entry does not name an agent or a grant.** It holds the path, the size, the
  bytes moved, the outcome, the reason and the session (`sessions/files/trail.rs`). The actor
  columns hold the operator, the kind and the token (LOG-005, LOG-018). The event sentence says
  "An operator uploaded a file", which is wrong for an agent.

## Items of AXT-096

Result: **works** = the code has it today; **refused** = the code or this review rejects it as
written; **not tested** = it does not exist, so nothing could be run.

| Item | Result | Evidence and condition |
| --- | --- | --- |
| Only the operator, with a login or browser token, starts a transfer | refused | Not true today for an agent that holds a login token (F3). |
| An API key does not call `openFiles` | works | `openFiles` and `startSession` are in `API_KEY_REFUSED_ROOTS`. Read, and covered by the guard tests of the hub; not run again for this record. |
| An API key does not call a new mutation of the section | not tested | No new mutation exists. Each one must be added to the list; a test must hold it. |
| A grant lets a named agent start a transfer on a named device | refused | F1. |
| Writes only to the inbox | not tested | No grant path exists. F2: the tunnel does not bound a path. |
| Reads only from the inbox | not tested | The same. A download follows a symbolic link (`device.rs`, `open_download`). |
| The tool carries no file bytes | not tested | No tool exists. `anima mcp` returns no file content today. See F4. |
| The hub opens a short-lived session only for the files tunnel | refused | The hub does not open it today: the command line does, and the session opens a terminal (`anima-cli/src/sessions/files/session.rs`). A hub session for a grant is new work. It must be one that cannot open a terminal tunnel. |
| The audit entry: path and size, no content | works | For the existing tunnel. It needs the agent and the grant (F6). |
| A size limit applies | not tested | None exists (F5). |
| No transfer before this review and OD-AXT44, OD-AXT45 | works | No code of an agent-started transfer exists. |

## Blast radius on MCP-006

The exception is written in [cli-mcp-plan.md](../../plans/cli-mcp-plan.md) with no effect. A build
changes: MCP-006 in effect (a tool that opens a session, though only for files); the tool list and
its default states (MCP-024 makes a change tool `allow` by default, so this tool needs the state
`ask` or `off` by name); the list of refused root fields; the audit entry; K4 Section 9
(a session with no terminal); and each MCP client, also the remote MCP server of a hosted hub
(AXT-071). The remote server must not list the tool.

## Recommendations (the operator decides)

**OD-AXT44, the scope of the grant.** Upload into the inbox only. No download and no `anima cp`
in the first version: a download gives an agent the content of a file from a different machine,
and a copy joins two machines. One grant names one agent identity and one target device, has an
end time, and the operator can revoke it. No grant for "all agents" or "all devices". The source
is a file in the inbox or in the working folder of the thread of that agent, a regular file,
with links resolved and checked. The tool is in the state `ask` by default.

**OD-AXT45, the size limit.** 100 MiB for each file, and 500 MiB for each grant in 24 hours. The
numbers are a judgement, not a measurement. They cover screenshots, logs and small build files.
A larger transfer stays a step of the operator. Check the free space before the first byte
(RA-038).

## Conditions before AX64

1. A decision on the identity of the agent (F1), and a new text of AXT-096.
2. The hub builds the target path and refuses a linked inbox (F2), with tests.
3. A bound on the source (F4).
4. The size limits and RA-038 (AX54).
5. The audit entry and the event sentence name the agent and the grant (F6).
