# The copy of a sign-in from a node to the hub (K8 Section 14 and one K1 read), approved by R-NEW-codev6h

Status: **approved under CON-001 by R-NEW-codev6h (2026-12-08), with OD-THR145 B, OD-THR146 A and OD-THR147 A.**
The hub does not serve it yet, and nothing of it is built. Task TH205 moves Section 14 below into
[daemon-push.md](daemon-push.md) and the K1 text into [schema.graphql](schema.graphql), as TH31 did for R-460. This text changes only by a ruling.

Owner: task TH204 of [agent-threads.md](../docs/proposals/agent-threads.md) (its report: `copyAgentSignInToHub`
has no transport, and the daemon has no sign-out report). The rules that this text cannot hold, the threat model
and the open decisions are in Section 6.15.2 of that document. Decisions: OD-THR145 to OD-THR147 (decided, R-NEW-codev6h). Each
line that comes from one of them names it.

Requirements: THR-264 (the hub copies the sign-in from a node that the person names, and deletes the copy when
the person signs out on that node), THR-273, THR-285, the exception of BOT-020 of
[bots.md](../docs/proposals/bots.md) (R-NEW-codev6d, item 4), BOT-022 (the sign-in state comes from the status
command of the program, not from its login file), LOG-007, MCP-004. K1 `copyAgentSignInToHub`,
`removeHubAgentSignIn` and `hubAgentSignIns` are approved (R-NEW-codev6f) and do not change here.

## 14. The copy of a sign-in (TH204; THR-264; approved, R-NEW-codev6h)

The hub asks a node for the login file of one agent program only when a person asks for it with
`copyAgentSignInToHub`. The daemon reads the file, checks it, and sends it one time. The hub seals it with the
credential key of the hub (TH204) and keeps the plain bytes only in memory until then. Separately, the daemon
reports the sign-in state of each program in its batches, so the hub deletes a copy when the person signs out on
the node.

| Route | Credential | Body limit | Success |
| --- | --- | --- | --- |
| `POST /daemon/v1/sign-ins/requests` | Daemon token, `Authorization: Bearer` (and the signature of Section 12 when OD-THR146 says so) | 4 KiB | 200, `SignInRequests`; or 204, empty |
| `POST /daemon/v1/sign-ins/copy` | As above | 96 KiB | 204, empty |

Both answers carry `Cache-Control: no-store`. Both routes are logged by their template only. No log line, event,
metric, error text, trace field or `Debug` output of either side holds a byte of a sign-in, its base64, its path,
its account, or a `request` value (LOG-007).

### 14.1 The switch at the machine (OD-THR145)

A daemon gives a sign-in only for a program that the person permitted at that computer. The hub cannot change
the switch.

- The file `sign-in-copy.json` in the daemon's folder (Section 2): `{ "programs": ["claude_code", "codex"] }`.
  At most 4 KiB. Absent, empty or unreadable means "no program". A name that the daemon does not know is ignored.
  The file has the owner and the mode rules of the daemon's folder (Section 2).
- `anima-daemon sign-ins allow <program>` and `anima-daemon sign-ins deny <program>` write it (a temporary file in
  the same folder, then a rename). The desktop app of that computer can write it with the same command.
- The daemon reads the file again at each request of Section 14.3, so a `deny` applies at once.

### 14.2 The report of the sign-in state (`signIns`)

`Batch` gains the optional member `signIns`:

```json
"signIns": {
  "revision": 3,
  "programs": [
    { "program": "claude_code", "state": "signed_in", "copy": "permitted" },
    { "program": "codex", "state": "signed_out", "copy": "off" }
  ]
}
```

- `revision`: an integer from 1 to 2⁵³ − 1. The daemon keeps it across restarts and makes it greater each time
  its list changes (as Section 13.1).
- `programs`: 0 to 4 rows, no two with the same `program`. `program` is `claude_code` or `codex`; the hub drops a
  row of a program that it does not know.
- `state`: `signed_in`, `signed_out` or `unknown`. The daemon takes it from the status command of BOT-022
  (`claude auth status`, `codex login status`): the exit code only, with a limit of 10 seconds. It never opens the
  login file for this. `unknown`: the program is not installed, the command did not end in time, or its exit code
  has no meaning that BOT-022 names.
- `copy`: `permitted` (the program is in the file of Section 14.1 and the platform is supported), `off` (it is
  not in the file), or `unsupported`: Claude Code on macOS, which keeps its sign-in in the Keychain and not in a
  file (R-NEW-codev6e leaves this not verified; this draft does not read the Keychain); and each program of a daemon
  that runs as the systemd system unit (AIS-024), which is not the user of the program.
- The member does not depend on `sendAccounts` or on `agentUsage.state`. It holds no account, address, path or
  token.
- The daemon sends it in the first batch after each start, and in each batch after its list changed, until an
  `Accepted` answer names its revision or a greater one: `Accepted` gains `signIns: { "revision": <stored> }`.
- A malformed member refuses the batch (`MALFORMED`).

The hub writes the list in the push transaction. Only a strictly greater `revision` replaces the stored list of
the device. Then, in the same transaction, for each row with `state` `signed_out`, the hub deletes its copy of
that program when the copy came from this device (`Removal::SignedOut` of TH204) and writes the audit entry
`agent.sign_in.remove` with the cause `signed_out`. A row with `unknown`, a program with no row, and `copy` `off`
keep the copy. The deletion of a device deletes each copy that came from it, with the cause `device_removed`.

### 14.3 The request (`POST /daemon/v1/sign-ins/requests`)

This is the long request of Section 13.2, for sign-ins (OD-THR147). The daemon listens on no port.

- The daemon holds this request open only while the file of Section 14.1 names at least one program. The body is
  `{ "device": "<device>" }`.
- The hub holds the request for at most 25 seconds. When a person asks for a copy from this device, the hub answers
  `200` with `SignInRequests`:

  ```json
  { "requests": [ { "request": "8d2f…", "program": "codex" } ] }
  ```

  with exactly one request. `request` is a random UUID (version 4, from the OS random source). When no request comes
  in 25 seconds, the hub answers `204`. The daemon asks again at once after an answer, and after 5 seconds after a
  failure. At most one such request of a device is open at once; a second gets `503 UNAVAILABLE`.
- The hub counts a device as up for copies while it holds a request of this route, and for 35 seconds after the
  start of the last one.
- A request is single use and short-lived. The hub keeps it in memory only, bound to the operator account of the
  device, the device and the program. It ends at the first copy of Section 14.5 that names it, 20 seconds after the
  hub made it, when the mutation that made it ends, and when the hub stops. The hub holds at most one request for
  each device and at most 4 in all; a further `copyAgentSignInToHub` gets `UNAVAILABLE`.

### 14.4 What the daemon does with a request

In this order. Each step that fails sends the copy of Section 14.5 with that `state` and no `signIn`.

1. The program must be in the file of Section 14.1, read now. Else `off`.
2. The platform must be supported (Section 14.2, `unsupported`). Else `unsupported`.
3. The path is fixed for each program, below the home folder of the user that runs the daemon, as the user
   database names it (not `HOME`, `CLAUDE_CONFIG_DIR` or `CODEX_HOME`): `.claude/.credentials.json` for
   `claude_code`, `.codex/auth.json` for `codex`. The request names no path, user or account.
4. The daemon opens each folder of the path below the home folder without following a link (`O_DIRECTORY |
   O_NOFOLLOW`, relative to the folder above). Each must be owned by the user and not writable by the group or
   others. It opens the file the same way (`O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC`). No file: `missing`.
5. On the open descriptor (not on the path), the file must be a regular file, owned by the user, with no access for
   the group or others (mode `0600` or stricter), with one link (`st_nlink` 1), and of 1 to 65 536 bytes. Else
   `refused` (the type, owner, mode or link) or `too_large`.
6. The daemon reads at most 65 537 bytes. More than 65 536: `too_large`. The bytes must be UTF-8 and one JSON
   object; the daemon checks this and reads no member. Else `unreadable`.
7. It sends the copy one time, with `state` `sent`. It does not send it again after a failure: the person asks
   again. It wipes each buffer that held the bytes when it is dropped.

The Rust type of the bytes on both sides has no `Debug`, `Display`, `Clone` or `Serialize` that can print them, and
wipes on drop (as `daemon_core::wire::KeyValue`, Section 9).

### 14.5 The copy (`POST /daemon/v1/sign-ins/copy`)

The body is `SignInCopy`:

```json
{ "device": "<device>", "request": "8d2f…", "program": "codex", "state": "sent", "signIn": "<standard base64>" }
```

- `state`: `sent`, `off`, `unsupported`, `missing`, `refused`, `too_large` or `unreadable`. `signIn` is present
  exactly when `state` is `sent`: the standard base64 of 1 to 65 536 bytes.
- The hub checks, in this order: the bearer, the signature (OD-THR146), the size, the JSON (`MALFORMED`), the device
  (`WRONG_DEVICE`). Then it looks for an open request with this `request`, this device and this `program`. When none
  matches (unknown, ended, of a different device or program), it answers `204` and drops the body, so the route
  tells nothing about a request.
- A body that breaks a rule gets `400 MALFORMED`, and the request that it names ends with `UNAVAILABLE`.
- With `sent`, the hub decodes the bytes, seals them and keeps the copy (TH204: it replaces an earlier copy of that
  program), writes the audit entry `agent.sign_in.copy`, ends the request and answers `204`. With any other
  `state`, it ends the request with that state.
- The hub never echoes the body. It wipes the buffer of the body and of the decoded bytes when it drops them.

### 14.6 What a device with no `confirmed` key gets

OD-THR146 is (A) (R-NEW-codev6h): before step 1 of K10 Section 15.11 is built, both routes take the
daemon token alone, on devices that the operator owns alone, as R-460 permits for the starts of threads; after it,
both routes need the signature of Section 12, as `POST /daemon/v1/keys/fetch` does.

## K1: the read of the sources and the errors of the copy

```graphql
extend type Query {
  "NEW. For each node, and each program that the node reports: its sign-in state and whether the hub can copy its sign-in (K8 Section 14.2). Person only. No MCP tool: it names the place of a sign-in (THR-281)."
  agentSignInSources(program: AgentThreadLaunchProgram): [AgentSignInSource!]!
}

"NEW. What one node reports about one program. No account, address, path or token."
type AgentSignInSource {
  deviceId: ID!
  program: AgentThreadLaunchProgram!
  state: AgentSignInState!
  copy: AgentSignInCopy!
  reportedAt: DateTime!
}

"NEW. From the status command of the program (BOT-022)."
enum AgentSignInState { SIGNED_IN SIGNED_OUT UNKNOWN }

"NEW. PERMITTED: the switch at the machine permits it (OD-THR145). OFF: it does not. UNSUPPORTED: Claude Code on macOS (the Keychain), or a daemon of the system unit."
enum AgentSignInCopy { PERMITTED OFF UNSUPPORTED }
```

`copyAgentSignInToHub` (approved, R-NEW-codev6f) waits at most 20 seconds for the copy. Its errors are the codes of
K7; this draft adds no code. The messages are fixed sentences and name no value of the file:

| Result of the request | K1 error | Message (the client shows it) |
| --- | --- | --- |
| `sent` | none | — |
| The node is not up for copies (down, or its switch names no program), no answer in 20 seconds, or too many requests | `UNAVAILABLE` | "<node> is down, or it does not permit a copy. At that computer, run `anima-daemon sign-ins allow <program>`." |
| `off` | `VALIDATION`, field `device` | "<node> does not permit a copy of <program>. At that computer, run `anima-daemon sign-ins allow <program>`." |
| `unsupported` | `VALIDATION`, field `device` | Claude Code on macOS: "Claude Code on macOS keeps its sign-in in the Keychain. Anima cannot copy it. Name a Linux node." System unit: "The daemon of <node> runs as a system service and cannot read the sign-in of a person." |
| `missing` | `VALIDATION`, field `device` | "<program> is not signed in on <node>, or it keeps its sign-in in a place that Anima does not read." |
| `refused` | `VALIDATION`, field `device` | "The sign-in file of <program> on <node> has an owner, a mode or a link that Anima does not accept. It must be a plain file with mode 0600." |
| `too_large`, `unreadable` | `VALIDATION`, field `device` | "The sign-in file of <program> on <node> is not a sign-in that Anima can copy." |
| The device does not exist or is of a different account | `NOT_FOUND` | — |

The client reads `agentSignInSources` before it offers a node: a node with `UNSUPPORTED` shows in grey with the
sentence of its row, and a node with `OFF` shows the command that turns it on. It never shows a path or an account.
