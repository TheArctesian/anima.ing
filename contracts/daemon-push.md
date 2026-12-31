# K8 — Daemon push: enrolment, push, renewal and update

Status: **frozen for Phase 3** (CR-15, R-092; change only through a programme ruling, CON-001). Written by
WP-54 T2. Spec: MET-011 to MET-020, LOG-007, NET-002, NET-003, P3-004. Rust types: `daemon_core::wire`.
The drive kinds and `drives` (MET-027, MET-028) were added by the operator's ruling of 2026-11-12 (PKG-001, CR-24).
The link origin of Section 1 was added by the operator's ruling of 2026-11-15 (one-click plan, S5). R-172
(operator, 2026-11-18) changed it from a local port to a Unix socket (task W0).
The check of the peer of the socket and the move of an old link origin to the socket (Section 1) were added by
R-317 (made overnight by the orchestrator, not yet confirmed by the operator).
The `daemonVersion` member of Section 4 was added by R-122 (operator, 2026-11-16).
The `agentUsage` member of Section 4 was added by R-135 (operator, 2026-11-17; AIS-018, AIS-019, AIS-022 to
AIS-024).
The `address` of `agentUsage.accounts` (Section 4) was added for THR-149 of
[agent-threads.md](../docs/proposals/agent-threads.md) (the operator's words "we do whatever t3 code does" and
"Send the address", relayed by the orchestrating session, 2026-11-21). It is an optional member, so it needs no new
version of this contract (Section 1).
Section 8 (the update), the `update` member of Section 4 and the two update routes were added by R-139
(operator, 2026-11-17; ROL-008 to ROL-013, ROL-028 to ROL-032, ROL-040 to ROL-045). They are ruled and
not built: no hub and no daemon has them yet.
Section 9 (operational keys), the `keys` member of Section 4 and of `Accepted`, the fetch route and the refusal
`NO_KEY` were added by R-147 and R-148 (operator, 2026-11-18; K-E5 Section 2.1). They are optional members, so
they need no new version of this contract (Section 1).
The socket of the hub for its own daemon (Section 1, task HM-T35) and the batch of the daemon in the container of a hosted hub (Section 4; HMD-071, HMD-072, HMD-074 of
[hosted-mode.md](../docs/proposals/hosted-mode.md), task HM-T34) were approved by R-305 (operator, 2026-11-20; CON-001). They use only kinds and members that exist, so they need no new version of this contract.
The kind `battery_percent` and the member `batteries` of Section 4 (MET-032, CAP-004; R-303) were approved
with them by the same ruling. They are optional, so they need no new version of this contract.
The first wait after a failure in Section 7 was changed from 10 to 2 seconds by R-312 (orchestrator, 2026-11-21,
made overnight, not yet confirmed; CON-001). It changes no message, so it needs no new version of this contract.
The clear of the need of a daemon in Section 4 was added by R-364 (made overnight, not yet confirmed; CON-001).
It changes no message, so it needs no new version of this contract.
The `profile` of an entry of `agentUsage.accounts` (Section 4) and `profileHandles` of `Accepted` (Section 8.2) were added
by R-787 (the operator, 2026-12-10, in a question card; OD-E37; CON-001). The reading of the folders of the
account profiles (Section 4) was added by R-788 (the operator, 2026-12-10, in a question card; CON-001).
They are optional members and a wider read of the same files, so they need no new version of this contract.
The source `grok` of `agentUsage` and the read of the session files of Grok (Section 4) were added by R-904
(the operator, 2026-12-17: "go t3 code does it, but yet add grok"; AU-20; CON-001). A hub older than it drops a session
day of a source that it does not know, so they need no new version of this contract.
The account of Grok in `agentUsage.accounts`, with the limit of its plan, and the read of the token of the Grok sign-in for
that one billing address (Section 4) were added by R-903 (the operator, 2026-12-17: "b"; OD-E38, AU-21;
CON-001). They use a source and members that exist, so they need no new version of this contract.
Section 12 (the key of a device: the member `hub` of `Enrolled`, the member `key` of the enrolment and of the
renewal, the route `POST /daemon/v1/device-key`, the member `rotateKey` of `Accepted`, the header `Anima-Signature`
on each route after the enrolment, and the refusal `SIGNATURE_REFUSED`) was added by R-750 (operator, 2026-12-05;
CON-001; OD-W55; task W7). Its members are optional for an older side, and the refusal applies only to a device that
has a key, so it needs no new version of this contract. Nothing of it is built yet. The member `hub` of `Accepted`
(R-812) and the token alone on `POST /daemon/v1/device-key` (R-813) were added by the operator on
2026-12-06 (CON-001; OD-W60, OD-W61). The member is optional and the route refuses less, so they need
no new version of this contract.
Section 13 (the references to the agent sessions of a node: the member `sessionReferences` of `Batch` and of `Accepted`,
and the routes `POST /daemon/v1/sessions/reads` and `POST /daemon/v1/sessions/content`) was added by R-767
(operator, 2026-12-08; CON-001; THR-286 to THR-288; task TH200). Its members are optional and its routes are new, so it
needs no new version of this contract. The hub side is built by TH200; the daemon side is task TH202.
Section 14 (the copy of a sign-in from a node: the member `signIns` of `Batch` and of `Accepted`, the routes
`POST /daemon/v1/sign-ins/requests` and `POST /daemon/v1/sign-ins/copy`, and the switch file `sign-in-copy.json`) was
approved by R-770 (operator, 2026-12-08; CON-001; THR-264; OD-THR145 B, OD-THR146 A, OD-THR147 A) in
[agent-sign-in-copy.md](agent-sign-in-copy.md), and task TH205 moved it here. Its members are optional and its routes
are new, so it needs no new version of this contract. The hub side is built by TH205; the daemon side by TH206.
The `containers` member of Section 4 was added by R-820 (operator, 2026-12-05; HOST-018, task H10; CON-001).
It is an optional member, so it needs no new version of this contract (Section 1).
The `daemonBuild` member of Section 4, the rule that a daemon with no release version sends no `daemonVersion`,
and the state "Updated with Anima OS" of Section 8.4 were added by R-897 (operator, 2026-12-17; ROL-051 as changed;
CON-001; task U29 of [daemon-and-hub-update-plan.md](../docs/plans/daemon-and-hub-update-plan.md)). The state of an
Anima OS machine is the one that AOS-030 of [spare-computer-os.md](../docs/proposals/spare-computer-os.md) names. The
member is optional, a hub older than R-897 ignores it, and a daemon older than R-897 sends none, so the change needs
no new version of this contract and no `/daemon/v2/` (Section 1).
The `osUpdate` member of Section 4 was added by R-905 (operator, 2026-12-17; OD-AOS19; CON-001; AOS-026, AOS-034,
AOS-046; task OS5-A7 of [spare-computer-os.md](../docs/proposals/spare-computer-os.md), Section 18.2). It is optional, a
hub older than R-905 ignores it, and only a daemon that sends `daemonBuild.updater` `anima_os` sends it, so the change
needs no new version of this contract. The hub answers it with no instruction. The member `osUpdate` of `Accepted` for
AOS-030 is not in this change: it waits for U6. The daemon of OS5-A7 sends `release`, `staged`, `boot`, `last` (for a
held or a refused release only) and `unattended.enabled`: `anima-os-update status` gives no other member yet, so the
others stay absent until it does.

The `networkInterfaces` member of Section 4 (RA-075, TRL-004) was added by R-911 (operator, 2026-12-18; CON-001;
task TRL-T3 of [connectivity-lessons-plan.md](../docs/plans/connectivity-lessons-plan.md)). Its member names, its kinds and
its limits are details that the task chose; they go to the operator as a question before the merge into `dev` (OD-TRL1).
It is an optional member: a hub older than R-911 ignores it, and a daemon older than R-911 sends none, so the change
needs no new version of this contract.

The `machineCheck` member of Section 4 was added by R-986 (operator, 2026-12-29; OD-AOS23; CON-001; AOS-048; task OS3-R30
of [spare-computer-os.md](../docs/proposals/spare-computer-os.md)). It is optional: a hub older than this change ignores it, and an
image or a daemon older than this change sends none, so the change needs no new version of this contract. The hub answers it with no
instruction.

The `keepAwake` members of Section 4 and of `Accepted` (Section 15) were added by R-939 (operator, 2026-12-24;
CON-001). They are optional: a hub older than this change ignores the member of the batch, and a daemon that does not send
it gets none in the answer, so the change needs no new version of this contract.

This contract and the work route contract K10 ([work-route.md](work-route.md); accepted by R-209, 2026-11-19) are the whole interface between `anima-daemon` and the hub. The daemon makes the requests of K8 and of K10 and no other.

## 1. Transport

- HTTPS to the hub's public origin (`ANIMA_PUBLIC_ORIGIN`, `https://hub.anima.ing`), tcp 443, at the hub's VPN
  address (MET-020). The daemon verifies the certificate against the web PKI roots and the host name; there is
  no pin in Phase 3.
- In the link mode (`ANIMA_LINK_SOCKET` set on the hub) the daemon reaches the hub through `anima-link device`
  on its own computer, over a Unix socket (R-172, operator, 2026-11-18; task W0 of
  [projects-and-builds-plan.md](../docs/plans/projects-and-builds-plan.md)). The daemon's hub origin is
  `unix:<path>`: the absolute path of the socket that the link makes when it starts with
  `-daemon-socket <path>`. The daemon sends plain HTTP on the socket. The link authenticates the hub by its
  key and encrypts the request; the hub sees the request come from the device's link address.
  - The socket. The link makes it with mode 0600, in a folder that only its own user can reach: the folder
    has no access for the group or for others, that user owns it, and no folder above it lets a different
    user replace it. The link does not start with a different folder, and it does not replace a file that is
    not a socket. The link and the daemon run as the same user. For a user installation the folder is the
    daemon's own folder (Section 2) and the path is `<folder>/link.sock`. For a system installation on Linux
    the link for the daemon runs as the account of the daemon (`anima-daemon`) and the path is
    `/var/lib/anima-daemon/link.sock`, in the state folder of the unit, which the sandbox of the unit does
    not hide. The one-line installation for a computer without the app installs the link as a user unit.
    It uses `link.sock` in the user daemon folder. See HM-T33 and Section 8.1 of [hosted-mode.md](../docs/proposals/hosted-mode.md)
    (R-240, R-360, R-361, R-673).
  - How the daemon knows that the other end is the link. Before it makes its client, the daemon checks the
    folder of the socket by the rule of its own folder (Section 2): a real folder, owned by the user that
    runs the daemon, with no access for the group or for others, below no folder that others can write to
    without the sticky bit. If a thing is at the path, it must be a socket that the same user owns. If one
    check fails the daemon stops with an error and sends nothing. Then, for each request, after it connects
    and before it writes a byte, the daemon reads the peer of the connection from the kernel (R-317):
    the user of the peer must be the user that runs the daemon; on macOS, a daemon with a Developer ID
    signature also requires that the process of the peer is `anima-link` (its signing identifier) with a valid
    Developer ID signature of the same team, and that its file is the program that runs. The
    daemon asks the Security framework of macOS in its own process, anew for each request, with the requirement
    of the release, and starts no `codesign` program for it. A check with no answer in 5 seconds sends nothing
    also, and its error says that the computer was too busy, not that the program is a different one. The daemon takes its own team from its own signature only when
    `codesign --verify` of the running daemon agrees, so a file put in the place of the daemon stops it with an
    error; it does not make it a daemon with no signature. If the peer fails, the daemon closes the
    connection, sends nothing, and the request fails (Section 7). A daemon with no Developer ID signature (a
    build for development) and each daemon on Linux check the user only: on Linux a program of the same user
    can read the token file in any case (Section 2). Thus a program of a different user can neither open the
    socket nor listen at the path, and on macOS a program of the same user that only listens at the path
    gets nothing. A program of the same user that tries harder can still get the token: it can let a signed
    program take the process that made its socket, or start the signed link with settings of its own, and on
    Linux it can read the token store. A job must thus run as a different user (task W2).
  - The daemon sends no request to a TCP port in the link mode. It accepts `http` for no host:
    `enrol --hub http://127.0.0.1:<port>` is refused.
  - A daemon that was enrolled with the old link origin, `http://127.0.0.1:<port>`. Its configuration file
    and its token record keep that text; an update does not change them (ROL-018). The daemon reads the
    text as "the link of this computer": it uses the socket `link.sock` in its own folder and sends nothing
    to the port. At its start the daemon moves such an enrolment to the socket (R-317): when the program at
    the socket passes the check of the peer below (it writes nothing to it), the daemon writes `unix:<path>`
    into its token record first and then into its configuration, and from then on it is a link origin like any
    other. On macOS the path is `link.sock` in the default folder below the home folder of the account as the
    user database names it, not the folder that the environment names (`ANIMA_DAEMON_HOME`, `HOME`), because no
    value of the environment may decide where a token from the Keychain goes; until the move, the daemon sends only to a
    peer that passes the check: on macOS through that socket, on Linux through the socket in its own folder as before; and asks the socket of the move again
    each minute; when it passes, the daemon stops with an error, and the service manager starts it again for the
    move. The link of that computer must start with `-daemon-socket <path>`.
    Until it does, a push fails and the daemon keeps its samples (Section 7).
  - `anima-link device` keeps its local port for the desktop client. The daemon does not use it.
- In the container of a hosted hub (HMD-046; tasks HM-T35 and HM-T10 of
  [hosted-mode.md](../docs/proposals/hosted-mode.md)) the hub's own daemon reaches the hub through a Unix socket
  that the hub makes for it (`ANIMA_OWN_DAEMON_SOCKET`), with the origin `unix:<path>` as in the link mode. The
  hub makes the socket as it makes the socket of the link: mode 0600, in a folder that only the hub's user can
  reach, and it takes a connection only from a process of that user. The daemon runs as the hub's user and
  checks the folder by the same rule. On that socket the hub serves only the routes of this contract, and it
  takes each request as from its own device (HMD-045) at `127.0.0.1`; no request on it names a different
  device. `anima-local-hub` starts that daemon only when the program is in the folder of its programs.
- The daemon sends no cookie, follows no redirect (a 3xx is a failed request), ignores proxy variables
  (`HTTPS_PROXY`, `HTTP_PROXY`, `ALL_PROXY`), and listens on no port.
- Every route below sits behind the NET-002 layer like any other route, and is logged by its template only.
- Bodies are UTF-8 JSON, `Content-Type: application/json`. Member names are camelCase. Unknown members are
  ignored by both sides, so either side can add an optional member without a new version.
- Times are RFC 3339 UTC with `Z` and whole seconds (`2026-11-08T10:00:10Z`).
- A breaking change adds `/daemon/v2/`; the hub keeps `v1` for at least one phase.

| Route | Credential | Body limit | Success |
| --- | --- | --- | --- |
| `POST /daemon/v1/enrol` | Enrolment code, in the body | 4 KiB | 200, `Enrolled` |
| `POST /daemon/v1/threads/entries` | Daemon token, `Authorization: Bearer` | 512 KiB | 200, `ThreadUploadReceipt` (Section 4.2) |
| `POST /daemon/v1/push` | Daemon token, `Authorization: Bearer` | 512 KiB (MET-017) | 204, empty; or 200, `Accepted` (Section 8) |
| `POST /daemon/v1/renew` | Daemon token, `Authorization: Bearer` | 4 KiB | 200, `Renewed` |
| `POST /daemon/v1/update/record` | Daemon token, `Authorization: Bearer` | 4 KiB | 200, `ReleaseRecord` (Section 8) |
| `POST /daemon/v1/update/file` | Daemon token, `Authorization: Bearer` | 4 KiB | 200, the bytes of the file (Section 8) |
| `POST /daemon/v1/keys/fetch` | Daemon token, `Authorization: Bearer` | 4 KiB | 200, `FetchedKey` (Section 9) |
| `POST /daemon/v1/device-key` | Daemon token, `Authorization: Bearer` | 4 KiB | 200, `DeviceKeyState` (Section 12) |
| `POST /daemon/v1/sessions/reads` | Daemon token, `Authorization: Bearer` | 4 KiB | 200, `SessionReads`; or 204, empty (Section 13) |
| `POST /daemon/v1/sessions/content` | Daemon token, `Authorization: Bearer` | 2 MiB + 64 KiB | 204, empty (Section 13) |

After the enrolment, each request also carries the header `Anima-Signature` (Section 12).

The hub reads at most the limit and answers 413 without reading further. A body that has not arrived within
5 seconds is answered 503 `UNAVAILABLE` and written to the event log like a refusal (Section 6).

## 2. Secrets

R-460 permits the authenticated claims, reports, dispatch authorization, late evidence, control snapshot, command poll and result requests of [K10 Section 6.5](work-route.md#65-agent-threads-th30). Its device binding, link transport limits and pre-W7 restriction apply to all of them.

| Value | Format | Hub keeps | Lifetime |
| --- | --- | --- | --- |
| Enrolment code | `anima_enrol_` + 22 base64url characters (16 bytes, 128 bits, MET-012) | SHA-256 only | 15 minutes, one use |
| Daemon token | `anima_daemon_` + 43 base64url characters (32 bytes, MET-013, P3-004) | SHA-256 only | 365 days |

- Bytes come from the OS random source. Only canonical unpadded base64url of exactly 16 or 32 bytes is accepted,
  so each value has one spelling and no lookup runs for junk.
- The prefixes let a scanner find a leaked value. An API key (`anima_` + 43) never has the length of a daemon
  token. The access guard refuses, before any lookup, a bearer spelled exactly as a daemon token or an
  enrolment code: the prefix, then exactly 43 or 22 base64url characters. Any other text that starts with
  `anima_daemon_` or `anima_enrol_` is read as any other bearer: as an API key when it is `anima_` and the
  43-character spelling of 32 bytes, as a plain API token when it is that spelling in all, and is refused
  otherwise. Either way it is looked up only among API tokens and keys, so a daemon token never reaches
  GraphQL, a session or a read (MET-013).
- (R-126) The program was `anima-agent` and its token was `anima_agent_` + 43 base64url characters. Such a
  token is not a credential: migration 0718 deleted each token and each enrolment code, so each device enrols
  again. The access guard still refuses that spelling before any lookup, and a scanner still finds it.
- No log, event, metric, error message or response other than `Enrolled` and `Renewed` holds a code or a token
  (LOG-007, MET-013). The Rust types that hold them implement neither `Debug`, `Display` nor `Clone`, and wipe
  on drop.
- The daemon keeps the token in the macOS Keychain, or on Linux in a file with mode `0600` owned by the user that
  runs the daemon, written to a temporary file in the same folder and renamed (MET-013).

## 3. Enrolment (MET-012)

The operator makes a code with `enrolDaemon(deviceId)` (K1, signed-in operator only, never an API key, INT-003).
Making a new code for a device makes its earlier unused codes useless.

Request:

```json
{ "code": "anima_enrol_…" }
```

`Enrolled`:

```json
{ "device": "0192f5c4-…", "deviceName": "pop-os", "token": "anima_daemon_…", "expiresAt": "2027-11-08T10:00:00Z" }
```

- The hub marks the code used in the transaction that looks it up, before it makes the token. A second use
  fails, even when the first use failed later or its response was lost (MET-012).
- `deviceName` is the device's name: 1 to 64 characters (so at most 256 bytes) with no control
  character. The hub's rule for a device name has the same length (`daemon_core::wire::DEVICE_NAME_CHARS`)
  and refuses more characters, so the daemon keeps every name the hub can send. A device whose stored name
  breaks this rule (a row older than the rule) is not enrolled: the answer is `ENROLMENT_REFUSED`, its token
  and metrics source stay as they were, and the code is used, as any code is once tried (MET-012).
- A successful enrolment replaces any daemon token the device had, sets the device's metrics source to `daemon`
  (MET-011, which stops SSH collection), and writes one event (source `metrics`, severity info) naming the
  device.
- The request also carries the member `key`, and `Enrolled` the member `hub` (Section 12). A wrong proof of the key
  is the same `401 ENROLMENT_REFUSED` as a wrong code.
- Every refusal (unknown, expired or used code, or a malformed body) is the same `401 ENROLMENT_REFUSED`, so
  the answer says nothing about which codes exist. Each is written to the event log like a push refusal
  (Section 6), never with the code, at most once a minute per client address (CR-15).

## 4. Push (MET-014, MET-015, MET-017)

`Batch`:

```json
{
  "device": "0192f5c4-…",
  "series": [
    { "kind": "cpu_percent" },
    { "kind": "disk_percent", "label": "/" },
    { "kind": "gpu_percent", "gpu": 0 }
  ],
  "points": [
    { "at": "2026-11-08T10:00:10Z", "mean": [12.5, 40.1, 3.0], "max": [31.0, null, 9.5] },
    { "at": "2026-11-08T10:00:20Z", "mean": [11.0, 40.1, null] }
  ],
  "gpus": [ { "index": 0, "name": "Apple M3 Pro", "vendor": "apple", "hasVram": false } ],
  "drives": [ { "name": "nvme1n1", "kind": "nvme", "sizeBytes": 1000204886016, "mounts": ["/", "/boot/efi"] } ],
  "inventory": {
    "architecture": "aarch64", "os": "macos", "osVersion": "27.0",
    "tools": [ { "name": "cargo", "version": "1.91.0" }, { "name": "bun", "state": "timed_out" } ],
    "buildTargets": ["aarch64-apple-darwin"]
  },
  "agentUsage": {
    "state": "reading",
    "sessionDays": [
      {
        "source": "claude_code", "id": "6f0c2d9e-3b1a-4c55-9e7d-2a8b4c6d8e10", "day": "2026-11-08",
        "startedAt": "2026-11-07T22:14:03Z", "endedAt": "2026-11-08T09:58:41Z",
        "repository": "github.com/example/anima", "prompts": 6, "toolCalls": 41,
        "models": [
          { "model": "claude-opus-5-5", "inputTokens": 1520, "outputTokens": 18311,
            "cacheReadTokens": 2210450, "cacheWriteTokens": 90112 }
        ]
      }
    ]
  }
}
```

- `device`: the device ID from `Enrolled`. It must equal the token's device (MET-017).
- `series`: 1 to 256 entries, no two equal. `kind` is a `series.kind` text (`cpu_percent`, `memory_percent`,
  `memory_bytes`, `disk_percent`, `disk_bytes`, `network_in_bps`, `network_out_bps`, `uptime_seconds`,
  `load_1`, `load_5`, `load_15`, `gpu_percent`, `vram_percent`, `vram_bytes`, `gpu_temperature_c`,
  `gpu_power_w`, `gpu_memory_bytes`, `disk_read_bps`, `disk_write_bps`, `disk_busy_percent`, `battery_percent`). `gpu_memory_bytes` is the memory in use by a unified-memory GPU (Apple);
  it is never a VRAM value (MET-007, R-092 D-6). `disk_read_bps`, `disk_write_bps` and `disk_busy_percent` are
  one drive's activity (MET-028; `disk_busy_percent` is a percent kind). `battery_percent` is the charge of one
  battery (MET-032; a percent kind). `label` is present exactly for the disk kinds (the mount point), the network kinds (the
  interface name), the drive kinds (the drive name, as in `drives`) and `battery_percent` (the battery name, as in `batteries`): 1 to 128 bytes, no control character. `gpu` (0 to 63) is present exactly for the GPU kinds.
  The hub ignores a series whose kind it does not know, and the values in its column, so a newer daemon can
  talk to an older hub.
- `points`: 1 to 360 entries (one hour), `at` strictly increasing, each `at` a multiple of 10 seconds. A point
  covers the 10 seconds that end at `at`. `mean[i]` is the mean of the 2-second samples of `series[i]` in that
  window, or `null` when the window has none. `max`, when present, has the same length; only `cpu_percent`
  and `gpu_percent` columns may be non-null, and each is at least its mean. Every number is finite and at
  least 0; percent kinds are at most 100; a `gpu_temperature_c` is at most 1000 (°C) and a `gpu_power_w` at
  most 10 000 (W), and a batch with a value past either is `MALFORMED` (MET-002, CR-17). The daemon drops such a
  2-second sample before it makes a mean, so it never sends one.
- `gpus`: optional. The daemon sends it in its first batch after start and after each GPU discovery (at start
  and every 24 hours, MET-006), and again with the next batch until one is accepted, except after `MALFORMED`:
  then it waits for the next discovery, so a list the hub refuses cannot sink every later batch. Absent means
  "unchanged". `vendor` is `nvidia`, `amd`, `intel` or `apple`;
  `name` is 1 to 128 bytes, no control character; `hasVram` is false for `intel` and `apple` (MET-007).
- `drives`: optional (MET-027). The daemon sends the whole list in its first batch after start and again
  whenever the list it reads changes, and with each next batch until one is accepted, except after `MALFORMED`:
  then it waits for the next change. Absent means "unchanged", so a daemon older than drives keeps working.
  At most 32 drives with unique names; `name` is 1 to 128 bytes, no control character; `kind` is `nvme`, `ssd`,
  `hdd` or `disk`, and the hub reads a kind it does not know as `disk`; `sizeBytes` is at most 2^63 − 1;
  `mounts` holds at most 32 mount points, each 1 to 128 bytes starting with `/`, no control character, and is
  empty for a drive that is not mounted. macOS sends no `drives` (MET-031).
- `batteries`: optional (MET-032, CAP-004). The batteries of the device that power it: a laptop, a phone or a
  tablet. A battery of a mouse or of another device that is connected is not one. The daemon sends the whole
  list in its first batch after start and again whenever a battery comes or goes or its `state` changes, and
  with each next batch until one is accepted, except after `MALFORMED`: then it waits for the next change.
  Absent means "unchanged"; `[]` means that the device has no battery now. A device with no battery (a desktop
  computer, a server, the container of a hosted hub) sends no `batteries` and no `battery_percent`, so a client
  shows nothing for it. At most 8 batteries with unique names; `name` is 1 to 128 bytes, no control character;
  `state` is `charging`, `discharging`, `full`, `not_charging` (on mains, not charged) or `unknown`, and the
  hub reads a state it does not know as `unknown`. Optional: `secondsLeft`, the time to empty while it
  discharges or to full while it charges (at most 2^31 − 1), and `healthPercent`, the capacity when full
  against the capacity of its design (0 to 100). The charge itself is the series `battery_percent` with the same
  name as its label. Example: `"batteries": [ { "name": "BAT0", "state": "discharging", "secondsLeft": 9000,
  "healthPercent": 91 } ]`. The app of a phone or a tablet that pushes for its device (MOB-044) sends the same
  member and kind.
- `networkInterfaces`: optional (RA-075, TRL-004, R-911). The network interfaces of the computer, for
  Wake-on-LAN. Example: `"networkInterfaces": [ { "kind": "wired", "mac": "3c:22:fb:aa:bb:cc", "ipv4":
  ["192.168.1.20/24"], "defaultRoute": true }, { "kind": "wireless", "ipv4": ["10.0.0.7/16"] } ]`.
  - *Source.* Fixed files and fixed commands only (MET-002). Linux: the files `type` and `address` of each folder
    of `/sys/class/net`, and whether its `wireless`, `phy80211`, `bridge` and `device` exist; `/proc/net/route`;
    and `ip -4 -o addr show`. macOS: `/sbin/ifconfig`, `/sbin/route -n get default` and
    `/usr/sbin/networksetup -listallhardwareports`. Each command has a limit of 2 seconds. Windows sends none yet.
  - *When.* The daemon reads them at start and each minute. It sends the whole list in its first batch after
    start and again when the list that it reads changes, and with each next batch until one is accepted, except
    after `MALFORMED`: then it waits for the next change. Absent means "unchanged". A read that fails sends
    nothing; `[]` means that the computer has no interface to report now.
  - `kind`: `wired` (an Ethernet card on a bus: Linux type 1 with a `device` and no `bridge`; macOS a hardware
    port other than Wi-Fi that is not a bridge), `wireless` (Linux `wireless` or `phy80211`; macOS the port
    `Wi-Fi` or `AirPort`) or `virtual` (each other interface: a bridge, a tunnel, a VPN, a container network). The
    hub reads a kind that it does not know as `virtual`. Loopback is never in the list.
  - `mac`: optional. Six pairs of lower-case hexadecimal digits joined by `:`. It is absent for an interface with
    no Ethernet address, and for an address that is zero, a group address or locally administered (a randomized
    address, RA-075): the daemon never sends such an address.
  - `ipv4`: optional, at most 8. Each IPv4 address of the interface with the length of its prefix, written
    `a.b.c.d/p` with `p` from 0 to 32 and no other spelling. Absent means none.
  - `defaultRoute`: optional, `true` only for the interface of the default route with the lowest metric (macOS:
    the interface that `route -n get default` names). Absent means false.
  - At most 32 interfaces: only those with a `mac` or an `ipv4`, the `wired` and `wireless` ones first. The member
    holds no interface name and no other text from the device. A batch whose member breaks one of these rules is
    `MALFORMED`.
  - A MAC address and an IP address stay out of each log line, error text and event of both sides (LOG-007).
  - The daemon in the container of a hosted hub (`--hosted-hub`) sends no `networkInterfaces`.
- The daemon in the container of a hosted hub (`anima-daemon run --hosted-hub DIR`; HMD-071, HMD-072,
  HMD-074) sends only figures of that container. `cpu_percent` is the processor time of the control group of
  the container against the processors that it may use: the hard limit of `cpu.max`, else the count of
  processors that it may run on; a share of the time under load (`cpu.weight`) is not a limit. `memory_percent`
  and `memory_bytes` are the use of the control group (`memory.current` less `inactive_file`) against its own
  limit (`memory.max`); with no limit it sends neither. The disk is one `disk_bytes` series whose `label` is
  `DIR`: the bytes of the files of the data of the hub, which the daemon measures, with no `disk_percent`: the
  total and the free space of that file system are those of the pool. It sends no `load_1`, `load_5`,
  `load_15`, `uptime_seconds`, network kind, drive kind or GPU kind, `gpus` as `[]`, and no `drives`.
- `inventory.remoteAccess` (OS3-R11): optional `{ "sshUser": "admin", "rdpUser": "admin" }`;
  either user may be null. Each supplied user is 1–64 ASCII letters, digits, underscores, dots or hyphens.
  The daemon reads the root-installed `/etc/anima/remote-access.json` and the owner's private-link
  port list, `/var/lib/anima-link/open-ports`. It suggests a user only when the port is enabled and
  loopback negotiation sees an SSH banner on 22 or TLS-capable RDP on 3389. A missing or unreadable
  port list yields no user suggestions. The list must have the link's private ownership and
  permissions. During startup the daemon retries the access observations
  six times at ten-second intervals without rerunning the tool probes. Older hubs ignore this
  member. The authenticated batch can initialize only its own device, whose host must be an
  Anima private-link IPv6 address. The hub initializes untouched settings once; existing settings and later
  owner changes win. No credential, host-key acceptance or certificate bypass is supplied by this member.
  This is shared by CLI and GUI device connections; no new GraphQL operation or MCP secret tool is added.

- `inventory.remoteVncUser` (AnimaOS P3b, operator-authorized redesign, 2026-11-24): optional
  suggested username for a loopback VNC service on port 5900, with the same username bounds and
  private-port requirement as `remoteAccess`. The listener must offer VeNCrypt X509Plain as its
  only security path. It is a sibling field so older hubs ignore it without rejecting `remoteAccess`.
  The new hub initializes only unconfigured VNC settings on the authenticated private-link daemon
  device. All VNC rows predating the provenance migration are preserved, including disabled defaults
  with ambiguous history. Explicit edits always mark the choice configured, even if values do not
  change. The session establishes certificate trust, verifies credentials, and confirms that
  the private route works. The private-link owner controls port exposure.

- `distribution`: optional Linux distribution ID (DEV-016, R-758). The daemon reads
  `ID` from `/etc/os-release` (or `/usr/lib/os-release` when the first file is unavailable) at start
  and during its regular inventory probe. Known Fedora editions use `VARIANT_ID` as in DEV-016.
  It announces a changed ID and repeats it after 24 hours. The hub stores a valid ID only on the
  authenticated Linux device that uses daemon metrics. An absent or invalid ID keeps the stored
  value. Older hubs ignore the member.

- `inventory`: optional; the tool inventory (operator, 2026-11-15, CAP-020 to CAP-031; ruling number to be
  assigned). The daemon probes its tools at start and every 15 minutes and sends the whole inventory in its
  first batch after start, again whenever a probe result changes, and again when 24 hours have passed since it
  last handed one over even if nothing changed; and with each next batch until one is accepted, except after
  `MALFORMED`: then it waits for the next change or the next 24-hour announcement, so an inventory the hub
  refused once is sent again within a day (CAP-027). Absent means "unchanged", so
  a daemon older than the inventory keeps working. `architecture` is `aarch64` or `x86_64`; `os` is `macos`, `linux`, `windows` or `android`. Android uses the release from Build.VERSION.RELEASE for
  `osVersion` and reports no desktop tools or build targets. An ARM64 Android node may report the bundled `proot` version. This inventory entry does not grant Docker, Compose or build access and does not indicate a running service. On other systems, `osVersion` (macOS: `sw_vers -productVersion`; Linux: `VERSION_ID` of `/etc/os-release`, or the
  kernel release when there is none) is 1 to 64 bytes of `[0-9A-Za-z.+_-]`. `tools` holds at most 64 tools with
  unique names, each a `name` of 1 to 64 bytes of `[0-9a-z_.-]` and either a `version` of 1 to 64 bytes of
  `[0-9A-Za-z.+_-]` or a `state` that says why the tool, found, is not usable, never both (CAP-024). The
  `state` is a fixed code, never text from the device: `timed_out` (the version probe ran past its 5 seconds),
  `exited` (the program could not start or exited with a failure) or `no_version` (it ran but printed no
  version the daemon reads); `failed` stands for a reason the reader does not know. A tool the daemon did not
  find is not listed. The names the hub knows are `git`,
  `rustc`, `cargo`, `cargo-nextest`, `sccache`, `bun`, `node`, `xcodebuild`, `docker`, `podman`, `nix`, `claude`
  and `codex` (the installed model runtimes are not tools: they are in the optional member `runtimes`, which
  [model-work.md](compute/model-work.md) Section 8 defines, R-345); the hub drops a tool of any other name, and reads a `state` it does not know as `failed`, so a
  newer daemon can talk to an older hub, and an older daemon's `failed` is still taken. `buildTargets` holds at
  most 128 unique Rust targets
  (`rustup target list --installed`), each 1 to 64 bytes of `[0-9a-z_.-]`. No text in it is free text from the
  device: the daemon sends only values that pass these rules, and a batch whose inventory breaks one is
  `MALFORMED`. The daemon looks for each program first in its fixed tool folders (`~/.cargo/bin`,
  `/opt/homebrew/opt/rustup/bin`, `/opt/homebrew/bin`, `/usr/local/bin`, `~/.bun/bin`, `~/.local/bin`,
  `~/.docker/bin`, `~/.nix-profile/bin`, `/nix/var/nix/profiles/default/bin`), then in its `PATH`. On macOS it
  does not run Apple's placeholder `/usr/bin/git` or `/usr/bin/xcodebuild` unless the developer tools are
  present (`xcode-select -p` names a folder that exists), since a placeholder offers to install them. Each
  probe runs in a process group of its own that is killed when it ends. `claude` and `codex` write into their
  home folder even to print a version, so they run with `HOME`, `CODEX_HOME` and `CLAUDE_CONFIG_DIR` set to
  an empty temporary folder that is removed afterwards; no other probe has a home folder (CAP-025).
- `hardware`: optional; the hardware values (CAP-001 to CAP-005, CAP-032; R-165 permits this member, task L1-1 of
  the compute plan, CON-001). The daemon reads them with the inventory, at start and every 15 minutes, and sends
  them on the rules of `inventory`: in its first batch after start, again when a value changes or 24 hours have
  passed, with each next batch until one is accepted, except after `MALFORMED`. Absent means "unchanged", so a
  daemon older than it keeps working. Windows sends none yet. Members (a byte count is an integer of at most
  2^63 − 1; an absent value is one the daemon could not read, never zero):
  `systemMemoryBytes` (macOS `sysctl -n hw.memsize`; Linux `MemTotal` of `/proc/meminfo`); `unifiedMemoryBytes`
  (Apple silicon only: the system memory); `dedicatedMemoryBytes` (Linux: the sum of the video memory totals of
  `nvidia-smi` and the `amdgpu` sysfs files); `usableMemory` (Apple silicon only, CAP-005: `{ "bytes", "source" }`;
  `source` `wired_limit` is `sysctl -n iogpu.wired_limit_mb` × 2^20 when the operator set it above 0, at most the
  memory; `default_share` when it is 0, the default: three quarters of a memory larger than 36 GiB, two thirds of a
  smaller one, the share macOS gives the GPU and the value Metal reports as `recommendedMaxWorkingSetSize` on these
  machines; the daemon does not call Metal); `freeDiskBytes` (`statvfs` of the daemon's home folder, rounded down
  to whole GiB); `cpuFeatures` (at most 32 unique names of 1 to 64 bytes of `[0-9a-z_.-]` from a fixed list the
  daemon detects: `sse4.2`, `avx`, `avx2`, `fma`, `f16c`, `avx512f`, `avx512bw`, `avx512vnni` on `x86_64`; `neon`,
  `dotprod`, `fp16`, `i8mm`, `bf16`, `sve`, `sve2` on `aarch64`); `backends` (at most 16 with unique names, each
  `{ "name", "state"? }`: `name` is `metal`, `cuda`, `rocm`, `vulkan` or `cpu`; no `state` means usable; `state` is a
  fixed code (CAP-002): `no_device` (no GPU of the backend's vendor: the PCI vendors of `/sys/class/drm/cardN`),
  `no_driver` (CUDA: no `/proc/driver/nvidia/version`; ROCm: no `/dev/kfd`; Vulkan: no `*.json` in
  `/usr/share/vulkan/icd.d` or `/etc/vulkan/icd.d`), `no_permission` (ROCm: `/dev/kfd` is present and the daemon's
  user may not read and write it), `not_supported` (the backend does not exist on this system: CUDA, ROCm and
  Vulkan on macOS, Metal on Linux), and `failed` for a reason the reader does not know); `powerSource` (`mains` or
  `battery`, CAP-004: macOS `pmset -g batt`, Linux `/sys/class/power_supply` with the rules of the desktop's
  stay-awake control, AWK-006); `thermalState` (macOS only: `nominal` or `throttled` from `pmset -g therm`, throttled
  when `CPU_Speed_Limit` is below 100); `operatorActive` (macOS only: `HIDIdleTime` of
  `ioreg -c IOHIDSystem -d 4 -r -k HIDIdleTime` below 5 minutes). Each command has fixed arguments and a 2-second
  limit. The hub drops a backend of a name it does not know and reads a `state` it does not know as `failed`, and a
  `usableMemory.source`, `powerSource` or `thermalState` it does not know as absent, so a newer daemon can talk to
  an older hub. A batch whose `hardware` breaks one of these rules is `MALFORMED`.
- `containers`: optional (HOST-018, R-820). The processor and memory use of each container of
  the Docker engine of the machine. Example:
  `"containers": { "at": "2026-11-08T10:00:30Z", "items": [ { "id": "4f5c…", "cpuPercent": 3.5,
  "memoryBytes": 73400320, "memoryLimitBytes": null } ] }`.
  - *Source.* The daemon reads only files of the control groups. It opens no socket of the engine,
    starts no command and asks no other program. It reads below `/sys/fs/cgroup` only, follows no
    link, and reads no slice of a different user. The machine must have cgroup v2:
    `/sys/fs/cgroup/cgroup.controllers` exists. The folder of the engine must exist: for a system
    engine `system.slice/docker.service` (systemd driver) or `docker/` (cgroupfs driver); for a
    rootless engine of the user of the daemon, `user.slice/user-<uid>.slice/user@<uid>.service/app.slice/docker.service`
    or `user.slice/user-<uid>.slice/user@<uid>.service/docker.service`, where `<uid>` is the
    identifier of the user of the daemon. With no such folder the daemon sends no member: so macOS,
    Docker Desktop, Podman, cgroup v1, and a rootless engine with the cgroupfs driver or started by
    hand send none.
  - *Container folders.* `system.slice/docker-<id>.scope`, `docker/<id>`, and
    `user.slice/user-<uid>.slice/user@<uid>.service/user.slice/docker-<id>.scope`, where `<id>` is
    exactly 64 lower-case hexadecimal characters. From each folder the daemon reads `cpu.stat`
    (`usage_usec`), `memory.current`, `memory.stat` (`inactive_file`) and `memory.max`, and nothing
    else. A file larger than 64 KiB, or one it cannot read, makes it skip that container for that
    sample.
  - *Sample.* The daemon samples each 30 seconds. `at` is the time of the sample, a multiple of 10
    seconds. The daemon sends a sample with the next batch until a batch is accepted, except after
    `MALFORMED`: then it waits for the next sample, so a member that the hub refuses cannot sink each
    later batch. A newer sample replaces one that is not sent yet. Absent means "no new sample".
  - `items`: the containers read in this sample; a container that the daemon skipped is absent. At
    most 256 entries, no two with the same `id`; with more containers, the 256 with the highest
    `memoryBytes`. `[]` means that the daemon read no container. The member is at most 64 KiB as
    JSON; `cpuPercent` has at most two decimal places.
  - `id`: the `<id>` of the folder, the full container ID.
  - `cpuPercent`: the growth of `usage_usec` since the sample before of the same folder (the same
    path and inode), over the time between the two samples on a clock that does not go back, against
    the count of the online processors of the machine (`/sys/devices/system/cpu/online`), as
    `cpu_percent`; clamped to 0 to 100. `null` when there is no sample before: the first sample after
    the daemon starts, the first of a new folder, and a counter that went back.
  - `memoryBytes`: `memory.current` less `inactive_file`, a whole number of at most 2^53 − 1.
  - `memoryLimitBytes`: `memory.max` as a whole number, or `null` when it is `max` or larger than
    2^53 − 1.
  - The member holds no name, label, image, command, path, environment value or other text from the
    device. The daemon sends only values that pass these rules; a batch whose member breaks one is
    `MALFORMED` (Section 6).
  - The daemon in the container of a hosted hub (`--hosted-hub`) sends no `containers`.
  - The hub keeps only the last sample of each device. It replaces it only with a sample whose `at`
    is later, writes no series, no history and no audit entry, and deletes it with the device. A
    sample that it received more than 90 seconds before, by its own clock, is not current.
  - A hub older than this member ignores it, so the change needs no `/daemon/v2/`.
- `daemonVersion`: optional (R-122). The version of the `anima-daemon` that sent the batch, in each batch. It
  is 1 to 64 bytes of ASCII letters, digits, `.`, `-` and `+`, and starts with a digit; any other text is
  `MALFORMED`. A release build carries the release version (`ANIMA_VERSION`, as `anima` does). A build with no
  release version sends no `daemonVersion` and says so in `daemonBuild` (R-897): its version is unknown, and it never
  sends the crate version (`0.1.0`) in its place. Absent with no `daemonBuild` means a daemon older than R-122, or a
  daemon older than R-897 that was built with no release version; a hub older than R-122 ignores it. A daemon older
  than R-897 that was built with no release version sends the crate version, and the hub cannot tell it from a release.
- `daemonBuild`: optional (R-897, ROL-051). What the daemon says about its own program, in each batch:

  ```json
  { "daemonBuild": { "versionKnown": true, "commit": "2f2b1b6490c3a1e5d7f8a9b0c1d2e3f4a5b6c7d8", "architecture": "x86_64", "updater": "none" } }
  ```

  - `versionKnown`: true when the program was built with a release version (`ANIMA_VERSION`); the batch then has
    `daemonVersion`. False when it was built with none; the batch then has no `daemonVersion`, and a batch with both
    is `MALFORMED`.
  - `commit`: optional. The commit of the source that the program was built from (`ANIMA_COMMIT` at the build), 40
    lower-case hexadecimal digits. Absent means that the build did not know its commit.
  - `architecture`: the architecture that the program was built for (`x86_64`, `aarch64`), 1 to 32 bytes of
    lower-case ASCII letters, digits and `_`.
  - `updater`: how the program of this machine is replaced. `unit`: the second unit of ROL-015 is installed, so the
    daemon can update itself; such a daemon also sends the `update` member (Section 8.1). `none`: no second unit is
    installed; only a person can replace the program (ROL-044). `anima_os`: the program is part of the Anima OS
    image (the `ID` of `/etc/os-release` is `anima`) and is replaced only with the image (AOS-030); no daemon
    rollout includes the machine. A daemon that sends `none` or `anima_os` sends no `update` member. The hub reads
    an `updater` that it does not know as `none`, so a newer daemon can talk to an older hub.
  - A value that breaks these rules makes the batch `MALFORMED`. Absent means a daemon older than R-897, and a hub
    older than R-897 ignores it. The member holds no path, no host name and no other text from the device.
- `agentUsage`: optional (R-135; AIS-018, AIS-019). The use of the AI agent programs on the device: counts
  only, never the text of a session, a title, the path of a folder, a login, a token, or the identifier of an
  account (AIS-018, AIS-022). The token of the Grok sign-in that the daemon reads for the limit of a Grok plan
  (R-903, below) is never in it. Its member `accounts` gives the key, the email address, the plan and the limits
  of an account, and nothing else of it (THR-149). Absent means "nothing new": a daemon older than R-135 sends none and a hub
  older than R-135 ignores it, so the change needs no `/daemon/v2/`.
  - `state` says what the daemon can read: `reading` (it reads the session files of its user),
    `system_unit` (it runs as the systemd system unit, which cannot see the files of a user, AIS-024) or
    `turned_off` (the operator turned the function off on this computer, or its settings file cannot be
    read). It is 1 to 32 bytes of `[a-z_]`; the hub ignores a `state` it does not know and keeps the one it
    has. Only `reading` comes with session days: with any other `state`, `sessionDays` is `[]`.
  - `sessionDays` holds 0 to 16 entries, no two with the same `source`, `id` and `day`. Each entry gives the
    counts of one session on one UTC day, so the hub can sum exactly by day and by model:
    - `source`: 1 to 32 bytes of `[a-z_]`. The sources the hub knows are `claude_code`, `codex` and `grok`
      (R-904); the hub drops an entry of any other source, so a newer daemon can talk to an older hub. A hub
      older than R-904 drops each entry of `grok` in this way.
    - `id`: the session ID of the program, 1 to 64 bytes of `[0-9A-Za-z_-]`. A sub-agent's use counts under
      the session that started it: for Claude Code the session of the folder `<id>/subagents/`, for Codex
      the root of the chain of `parent_thread_id`; for Grok the name of the folder of the session.
    - `day`: the UTC day, `YYYY-MM-DD`, a real date. A count belongs to the day of the time of its line.
    - `startedAt` and `endedAt`: the first and the last time of the whole session (all its days), K8 times
      (Section 1), `startedAt` not after `endedAt`, and `day` from the date of `startedAt` to the date of
      `endedAt`.
    - `repository`: optional. The repository of the session's working folder (AIS-002, R-134): the `url` of
      the remote `origin` in the git configuration of the folder (of the main repository for a worktree),
      written `host/owner/name` with no scheme, user, password, token, port or `.git`. It is 1 to 200 bytes:
      a host of `[a-z0-9.-]`, then 2 to 4 segments of 1 to 100 bytes of `[A-Za-z0-9._-]`, none `.` or `..`,
      each after one `/`; the first segment is none of `Users`, `home`, `root`, `var`, `srv`, `opt`, `mnt`,
      `Volumes`, `tmp`, `private` and `data`, in any letter case. The name is never a folder path of a
      host (AU-5 security review): the daemon sends no `repository` for a local path, a `file://` URL, an
      scp-form remote (`host:path`) whose path starts with `/`, and a URL whose path breaks this rule.
      Absent when the folder has no such remote.
    - `prompts`: the prompts the operator typed on that day; `toolCalls`: the tool calls of the program on
      that day, sub-agents included. For Grok, as T3 Code reads it: each line whose update is `turn_completed` is one
      prompt and gives the tokens of each model of its `modelUsage` (of its totals, under the model `grok`, when it
      names no model; input is `inputTokens` less `cachedReadTokens` and `cacheCreationTokens`), and each line whose
      update is `tool_call` is one tool call.
    - `models` holds 0 to 16 entries with unique `model` names: the tokens of that day by model. `model` is
      1 to 64 bytes of `[0-9A-Za-z._:-]`; the daemon sends the name `other` for a model whose name breaks
      this rule, and for the smallest models when a day has more than 16. `inputTokens` are the input tokens
      not read from or written to the cache; `outputTokens` include reasoning; `cacheReadTokens` and
      `cacheWriteTokens` are the input tokens read from and written to the cache.
    - Every count (`prompts`, `toolCalls` and the four token counts) is a whole number from 0 to
      9 007 199 254 740 991 (2^53 − 1).
  - `accounts`: optional (R-313, AIS-022, THR-149, R-784). The accounts that the programs of the
    device use now, one for each account profile of a program (AU-16): 0 to 8 entries, no two with the same
    `source` and `key`. The daemon sends more than 4 entries, or two entries with the same `source`, only to a
    hub that answered `accountProfiles: true` (Section 8.2); to each other hub it sends at most 4 entries, no
    two with the same `source`, because such a hub refuses each other list as `MALFORMED`. Absent means "nothing new"; a daemon older than
    R-313 sends none, and a hub older than it ignores it. Present, even empty, it asks the hub for
    its account salt (Section 8.2). The daemon sends an entry only when it has the salt of the hub that
    it pushes to.
    - `source`: as in `sessionDays`.
    - `key`: 64 bytes of `[0-9a-f]`: the HMAC-SHA-256, written in lower-case hexadecimal, of the text
      `<source>:<identifier>` with the account salt as the key, where `<identifier>` is the identifier that
      the vendor gives the account (Codex: `account/read` or `creator_account_id` of a rollout; Claude
      Code, R-785: the `email` of the member `account` of its answer to `initialize`, in lower
      case, a line feed, and the `organization` of the same member, as Claude Code gives it; Grok,
      R-903: the `user_id` of the grok.com sign-in below, else its `email` in lower case). Never the
      identifier itself, and never the organization of a Claude Code account. The key is the
      stable identifier of the account at the hub: the hub groups devices by it.
    - `address`: optional (THR-149), the email address that the program is signed in with, as the program
      gives it: 3 to 254 bytes, one `@` with text before and after it, and no white space, control character,
      `<` or `>`; the hub refuses another form as `MALFORMED` before it writes. The daemon sends it only when the name that the program gives is such an address (Codex may
      give the name of a workspace instead, which is not sent). The address is personal data: neither side
      writes it in a log line, an error text or a notification (LOG-007, THR-149 point 7), the hub gives it in
      no diagnostics, and the hub deletes it with its device (DEV-015).
    - `profile`: optional (R-787, OD-E37), the handle that the person gave the account profile whose
      folder the program read (R-784): 1 to 32 bytes of `[a-z0-9-]`, a letter or a digit first, and not `usual`; the
      hub refuses another form as `MALFORMED` before it writes. Absent for the usual folder of the program. The daemon
      sends it only to a hub that answered `profileHandles: true` (Section 8.2). Neither side writes it in a log line,
      an error text or diagnostics (LOG-007); the hub deletes it with its account.
    - `plan`: optional, 1 to 32 bytes of `[A-Za-z0-9 ._-]`: the name of the plan as the program states it.
    - `limits` holds 0 to 8 entries with unique `window` names: `window`, 1 to 32 bytes of
      `[a-z0-9_ ]` (`five_hour`, `seven_day`, `300 min`; for Grok `weekly`, `monthly` or `subscription`, the kind
      of its current period); `usedPercent`, optional, a whole number from 0
      to 100; `resetsAt`, optional, a K8 time (Section 1); `reached`, true when the program said that the
      limit is reached.
    - Each entry replaces the earlier report of the same device, `source` and `key`. A present list is the whole
      set of the device: the hub deletes the report of each `source` and `key` that it does not name, with its
      address and its limits (THR-149). So a program that signed out, or a daemon whose `sendAccounts` is
      false (it then sends an empty list once after each start), leaves no address at the hub. The empty
      list that asks for the salt after a start also deletes the reports until the next batch gives them.
  - A batch whose `agentUsage` breaks one of these rules is `MALFORMED`. The daemon sends only values that
    pass them.
  - The daemon reads only the session files `~/.claude/projects/*/*.jsonl` (with the sub-agent files
    `~/.claude/projects/*/<id>/subagents/**/agent-*.jsonl`, at most 3 folders down) and
    `~/.codex/sessions/**/rollout-*.jsonl` (at most 4 folders down), the same files under the configuration folder
    of each account profile that the record of its runner names (R-788, R-784: `<folder>/projects/` for a
    profile of Claude Code, the folder of `CLAUDE_CONFIG_DIR`; `<folder>/sessions/` for a profile of Codex, the folder
    of `CODEX_HOME`), the files `<grok>/sessions/<working folder>/<session>/updates.jsonl` (R-904: `<grok>`
    is the folder that `GROK_HOME` names when it is an absolute path, else `~/.grok`; `<working folder>` is the
    working folder of the session, written with percent-encoding, and the daemon decodes it only to check the
    exclusions and to find the repository; it opens no other file of `<grok>` but `auth.json`, below), and of the nearest folder at or
    above each working folder that has a `.git`, and is below the home folder, only its `.git` link, the
    `commondir` file of a worktree and the git `config` file (AIS-022). It never opens a credential or
    settings file of the programs, with one exception below. It opens each of these files without following a symbolic link
    (`O_NOFOLLOW`), and only a regular file. It follows the folder that a `gitdir:` line or a
    `commondir` file names only when that folder is below the home folder, outside the guarded folders
    below, and is the same folder when every link on its path is resolved (AU-5 security review);
    else the session has no `repository`. On macOS it reads no git file under `~/Documents`,
    `~/Desktop`, `~/Downloads` or `~/Library/Mobile Documents`, so the system asks the operator for no
    access; such a session has no `repository`.
  - The account of Grok (R-903, OD-E38, AU-21): when `sendAccounts` is true, once in each read of the
    accounts (every 15 minutes) a daemon on Linux or macOS opens `<grok>/auth.json`, with no link followed, only when
    it is a regular file of mode 0600 of its user and of at most 64 KiB. Of it the daemon reads only the entry
    `https://accounts.x.ai/sign-in` (the grok.com sign-in, as Grok 1.0.106 documents it): its `key` (the token), its
    `user_id`, its `email` and its `expires_at`; it skips each other entry and field. With a token that has not
    expired and an identifier, it sends one `GET https://cli-chat-proxy.grok.com/v1/billing?format=credits` with the
    headers of the Grok program (`Authorization: Bearer`, `x-xai-token-auth`, `x-grok-client-version`, `User-Agent`):
    over HTTPS with the Mozilla web roots built into the daemon (not the store of the system), with no proxy and no redirect, and it waits at most 15 seconds and
    reads at most 64 KiB of the answer. The token goes to that host only: never in a batch, a log line, an error text
    or a file, and the copies that the daemon holds are wiped from memory after the request. Of the answer the daemon reads only
    `config.creditUsagePercent` and `config.currentPeriod` (`type`, `start`, `end`), as T3 Code reads them: one limit
    whose `window` is the kind of the period, whose `usedPercent` is the share (0 for a weekly or monthly period with no
    share whose start is before its end) and whose `resetsAt` is the end. The entry has no `plan` and no `profile`. A
    failed request sends the account with no limit; no usable sign-in sends no entry of `grok`. Until its runner of threads has answered once since the start of the daemon, the daemon sends no list of accounts, so that a list with only Grok does not delete the accounts of the runner at the hub.
  - The folders of the profiles (R-788): the daemon reads the record of its runner only when it is a
    regular file of mode 0600 of its user, of at most 8 MiB, and takes at most 6 profiles that keep the rules of a
    profile (R-784). It leaves out a folder that does not exist and, on macOS, a folder under one of the guarded
    folders above. Before it reads, it compares each folder by its real path, with every link resolved, and reads a
    folder only once, so that no file is counted twice. A session found in more than one folder (a folder copied from
    another) counts once, in the first: the usual folder, then the folders of the profiles by handle. A session counts
    for the profile of the folder that it was read from. The limits above, the count of files and the counts-only rule
    are the same for each folder.
  - Only a daemon that runs as the user of the operator reads the files: the launchd agent and the systemd
    user unit (AIS-024). A daemon whose `HOME` is not set, or is the state folder of the system unit
    (`/var/lib/anima-daemon`), or whose `ANIMA_DAEMON_HOME` is that folder, sends `system_unit`.
  - The operator's settings are the file `agent-usage.json` in the daemon's folder (MET-002):
    `{ "off": true, "excludedFolders": ["/Users/me/private"], "excludedRepositories": ["github.com/me/secret"], "sendAccounts": false }`,
    each member optional (`sendAccounts`, true when absent, sends `accounts`; THR-149), at most 64 KiB and at most 256 entries in each list. Each entry of
    `excludedRepositories` is written as `repository` is (above; letter case ignored) and does not end
    in `.git`. A session is not counted and not sent (AIS-008, AIS-023) when its working folder, or the
    main folder of its repository, each as written and with its links resolved when it exists, is under
    an excluded folder, as written or with its links resolved (by whole folder names; on macOS without
    letter case); or when its repository is excluded (letter case ignored); or when any repository is
    excluded and the name of its repository cannot be read (AU-5 security review). The daemon stops
    reading a file at the first line that names an excluded folder, and sends nothing of a file before
    a line of it has named its folder and the session is found not excluded. A settings file that
    cannot be read or parsed, that has a member not named here, or an `excludedRepositories` entry of
    another form, turns the function off (`turned_off`) and is logged once at start.
  - The daemon reads the files at start and every 15 minutes; it reads each file from where it stopped
    and skips a file whose size and modification time did not change. It sends `agentUsage` in its first batch
    after start (with its `state`, even with no session days), and each session day whose counts changed;
    at most 16 session days in one batch, the rest in the next batches; and the same until a batch is
    accepted, except after `MALFORMED`: then it drops the session days of that batch until their counts
    change. After a restart it sends every session day again, so the hub's upsert must be idempotent.
- `update`: optional (R-139). What the daemon says about its own update, in each batch (Section 8). Absent
  means a daemon that cannot update itself (ROL-044), and a hub older than R-139 ignores it.
- `keepAwake`: optional (R-939). What the daemon does about the sleep of its computer, in each batch (Section 15).
- `osUpdate`: optional (R-905; AOS-026, AOS-034, AOS-046). What the updater of Anima OS says, in each batch. Only a
  daemon that sends `daemonBuild.updater` `anima_os` sends it; from each other daemon, and in a batch with no
  `daemonBuild`, it makes the batch `MALFORMED`. The daemon reads it from `anima-os-update status` (OS5-R1): on Anima OS
  the root-owned socket `/run/anima-update-status.sock` of the group of the daemon gives the output of the fixed command
  `anima-os-update remote-status`, and the socket takes no request. The member holds fixed codes, versions and times
  only: never a job name, a container name, a path or other text from the device. Each time is in unix seconds, from 0
  to the end of the year 9999.

  ```json
  { "osUpdate": {
      "release": "20261217033000", "staged": "20261218033000", "channel": "stable",
      "checkedAt": 1797478200, "boot": "current", "hubConfirmed": false,
      "last": { "version": "20261216033000", "result": "rolled_back", "at": 1797391800 },
      "unattended": { "enabled": true, "window": { "start": "03:00", "minutes": 120 }, "waitingOn": ["session", "job"] },
      "restart": { "reason": "update", "deadline": 1797479100 } } }
  ```

  - `release`, `staged`, `last.version`: 14 ASCII digits, the UTC time of the release, as the feed writes it. `release` is
    the installed release, absent when the image does not record it. `staged` is absent when nothing waits.
  - `channel`: optional, `stable`, `preview` or `nightly`. The hub reads a channel that it does not know as absent.
  - `checkedAt`: optional, the last check of the signed feed; absent before the first (AOS-034).
  - `boot`: required (AOS-046). `current`: the device started the newest system that passed its gate; `fallback`: it
    started the previous system after a candidate fell back or a person rolled back; `unknown`: the gate has not
    decided. The hub reads a code that it does not know as `unknown`, and `unknown` is never healthy.
  - `hubConfirmed`: optional (AOS-026). Present only after a gate that waited for the hub; false when no batch was
    accepted in the window. The daemon clears it at the next accepted batch.
  - `last`: optional, the result of the newest update, with `version`, `result` and `at`, each required. `result` is
    `current`, `rolled_back`, `refused` (the device refused the release, for example a withdrawn one, AOS-027) or `held`
    (a quarantined release, OS5-A2). The hub reads a result that it does not know as `failed`.
  - `unattended`: optional (OS5-A2). `enabled` is required: whether the device restarts into a staged update with no
    person. `window` is optional: the daily window in device time, `start` as `HH:MM` from `00:00` to `23:59` and
    `minutes` from 1 to 1440. `waitingOn` is optional: what holds the restart, as kinds only, at most 16 entries:
    `job`, `agent`, `build`, `upload`, `container`, `session`, `reservation`, `window` or `other`. The names stay on
    the device (status of OS5-R1). The hub reads a kind that it does not know as `other` and keeps each kind once. `[]`
    means that nothing holds the restart; absent means that the device did not say.
  - `restart`: optional (AOS-046, the notice). Present in a batch that the daemon sends when a restart is dispatched,
    with `reason` (`update`, `planned` or `shutdown`; the hub reads a reason that it does not know as `planned`) and
    `deadline`, the time by which the device expects to be back. A deadline more than 30 minutes after the hub's clock
    makes the batch `MALFORMED`; a deadline that has passed is kept. The first batch after the start has `boot` and no
    `restart`: that is "ready".
  - Absent in a batch means that the daemon has no report: a daemon of an image older than R-905, or one that could not
    read the status. A member that breaks one of these rules makes the batch `MALFORMED`; the daemon sends only
    values that pass them. After `MALFORMED` it leaves the report out until its next read gives a changed status, or
    for at most 15 minutes. The daemon reads the status each minute.
- `machineCheck`: optional (R-986; AOS-048). The newest "Check this machine" of Anima OS, in each batch. Only a daemon that
  sends `daemonBuild.updater` `anima_os` sends it; from each other daemon, and in a batch with no `daemonBuild`, it makes the batch
  `MALFORMED`. The daemon reads it from the root-owned socket `/run/anima-machine-check.sock` of its group, which gives the output of the
  fixed command `anima-osd check --states` and takes no request.

  ```json
  { "machineCheck": { "checkedAt": 1797478200, "checks": [
      { "id": "os.docker", "state": "problem" }, { "id": "os.disk", "state": "ok" },
      { "id": "os.clock", "state": "could_not_check" } ] } }
  ```

  - **Privacy limit.** The member holds an identifier and a state for each check, and one time. It never holds the reason of a check, a
    count, a name, an address, a path, the output of a program or other text of the device. The command leaves the reason out before the
    daemon reads it. The daemon and the hub each read `id` and `state` as a word of a fixed list, so no other text goes further, into
    the database, a log or K1. A different value needs a new ruling.
  - `checkedAt`: required, when the daemon read the checks, in unix seconds by the clock of the device, from 0 to the end of the year 9999.
  - `checks`: required, 1 to 32 entries.
  - `id`: required: `os.docker`, `os.disk`, `os.memory`, `os.network`, `os.private-link`, `os.updates`, `os.workspace-image`,
    `os.agent-sign-in`, `os.clock` or `os.watchdog` ([control contract](../os/control-contract.md)). No known identifier is there twice.
    A side that does not know an identifier reads it as `unknown`.
  - `state`: required: `ok`, `problem` or `could_not_check`. A side that does not know a state reads it as `unknown`. The state of an
    `unknown` identifier is `unknown`. `unknown` is never healthy.
  - A member that breaks one of these rules makes the batch `MALFORMED`. After `MALFORMED` the daemon leaves the member out until its
    next read. It reads the checks one minute after its start and then each 10 minutes. When a read fails, it sends the report before,
    with its old `checkedAt`. Absent means that the daemon has no report: just after its start, or on an older image.
- `keys`: optional (R-147). `{ "held": [ { "name", "version" } ] }`: the versions in the daemon's key cache, in
  each batch (Section 9). At most 256 entries, no name twice, each `name` a key name of K-E5 Section 2 and each
  `version` at least 1; any other value makes the batch `MALFORMED`. Absent means a daemon with no key cache: it
  is told no keys. A hub older than R-147 ignores it.

The hub:

- stores each non-null mean as the sample of its series at `at` (10-second resolution, MET-015); the series
  key follows the SSH collector's rule for the same kind, label and GPU;
- folds `max` into the `max` column of the minute, hour and day aggregates; the samples hold the mean;
- skips a point whose series and `at` are already stored, so sending a batch twice adds nothing twice;
- keys a GPU series by its index: its label is the index as text. A GPU series with a `label` is `MALFORMED`;
- lets a device create at most 1024 series in any hour, counted by when the hub created each series, never
  by the times of its points: a batch whose new series would pass that is `MALFORMED` and stores none of it.
  One daemon has at most 615 series (at most 256 in one batch) (R-098 e, CR-20);
- with `gpus` present, replaces the device's GPU set with it; `[]` means the device has no GPUs now, and an
  absent `gpus` leaves the set as it is. A GPU that leaves the set keeps its series and their history
  (R-098 b);
- with `drives` present, replaces the device's drives with it in the same transaction; `[]` means the device
  has no drives now, and an absent `drives` leaves them as they are. A drive that leaves the list keeps its
  series and their history (MET-027);
- with `inventory` present, replaces the device's tool inventory with it in the same transaction, the tools
  and the build targets included; an empty `tools` or `buildTargets` means the device has none now, and an
  absent `inventory` leaves it as it is (CAP-029). Deleting the device deletes its inventory;
- with `hardware` present, replaces the device's hardware values with it in the same transaction; an absent
  `hardware` leaves them as they are (CAP-032, R-165). Deleting the device deletes them;
- with `networkInterfaces` present, replaces the device's interfaces with it in the same transaction, `[]` included;
  an absent member leaves them as they are (RA-075, TRL-004). When the device has no MAC address of RA-031, the
  hub fills it from the `mac` of the `wired` interface with `defaultRoute`, and marks it as reported; it never
  changes a MAC address that the operator typed, nor one that it filled before. When no interface qualifies, the
  field stays empty. A fill writes one event (source `metrics`, severity info) that names the device and holds no
  address. Deleting the device deletes its interfaces;
- with `agentUsage` present, in the same transaction (R-135; AIS-020, AIS-023): keeps its `state` as the
  device's usage state when it knows the state; and for each session day of a known source, upserts the
  session keyed by device, `source` and `id` (one session, never a copy: a later collector of the same
  session uses the same key, AIS-023), sets its start, end and repository to those of the entry (no
  `repository` clears it), and replaces the prompts, tool calls and model rows stored for that session
  and `day` with those of the entry. Sending the same entry again changes nothing. A session's model is
  the model of its rows with the most output tokens, the first by name on a tie. Absent `agentUsage`
  changes nothing. Deleting the device deletes its sessions and its usage state;
- keeps the `daemonVersion` of the newest accepted batch, or no version when that batch had none, and
  forgets it when it gives the device a new token (R-122). `Device.daemonVersion` serves it;
- keeps the `daemonBuild` of the newest accepted batch, or none when that batch had none, and forgets it when it
  gives the device a new token (R-897). `Device.daemonBuild` serves it, with `versionKnown`, `commit`,
  `architecture` and `updater`;
- with `osUpdate` present, keeps it as the newest report of the device, replacing the one before, and adds an entry
  to the update history of the device when its `last` has a version or a result that differs from the newest entry
  (AOS-034); with `osUpdate` absent, deletes the report and keeps the history. It serves the report as
  `Device.osUpdate`, and `restart.deadline` as `Device.expectedOfflineUntil` while the deadline is after the hub's
  clock and no batch came for the stale time of MET-018, 30 seconds (AOS-046): a daemon that still sends batches is
  never Expected offline. It answers with no instruction: the device decides its own restart (Decision 27). Deleting the
  device deletes its report and its history;
- with `machineCheck` present, keeps it as the newest report of the device, replacing the one before; with `machineCheck` absent, or
  when it gives the device a new token or revokes the token, deletes the report. It keeps no history. All `unknown` identifiers are one
  entry. It serves the report as `Device.machineCheck`, with a title and a help link that it makes from the identifier. When `checkedAt` is
  more than 30 minutes before the hub's clock, the report is out of date and each state is `OUT_OF_DATE`, never `OK`. The same holds, for as
  long as the hub keeps it, for a report whose `checkedAt` was more than 60 seconds after the hub's clock when it first came. It answers with no instruction. Deleting the device deletes its report;
- keeps the `keepAwake.state` of the newest accepted batch, or no state when that batch had none, and whether the
  device hosted applications at that batch (Section 15). `Device.keepAwake` serves the state;
- with `update` present, keeps it as the update state of the device (Section 8), and forgets it when it gives
  the device a new token; with `update` absent, the device has no update function (ROL-044);
- records the time of the last accepted batch for MET-018 (R-098 a). Any accepted batch resets it, even one
  whose series the hub all ignores; a refused batch does not. 30 seconds after the last accepted batch the
  device's metrics are stale: the hub writes one event (source `metrics`, severity warning) and serves
  `Device.metricsStale` true. The next accepted batch clears the mark and writes one event (severity info).
  It also clears what the daemon waits for from a person (`Device.daemonNeed`, which the desktop application of
  that computer sets through K1 while the daemon has no token, R-364); when it held one, the hub
  writes one event (source `metrics`, severity info) "The daemon on <name> no longer waits for a person."
  A daemon that has never pushed is not marked, and `metricsStale` is true for it. Stale changes no check:
  a stale daemon is never a Down check.

### 4.1 Agent thread summaries (TH20, R-431)

For TH30, record the first accepted summary observation in this transaction under the device/runner lock, as specified in [K10 Section 6.5](work-route.md#65-agent-threads-th30). Both ingestion paths share the same immutable observation. A row from either path still requires matching authenticated holder creation evidence before remote commands are eligible.

`agentThreads` is optional. An absent member leaves stored thread data unchanged. The member has
`count` (zero or more, at most 2³² − 1), `countRevision` and `summaries` (zero to 256 rows).
`count` gives the device's total after the exclusions of AIS-008. The device persists revisions
across restarts, increasing the revision of a count or row when it changes. Every revision
is an integer from 1 to 2⁵³ − 1. A batch can send a subset of summaries.

A summary has `runnerId` (a non-nil UUID, unique within the list), `program` (`claude_code` or
`codex`; also `grok`, only to a hub that named it in `threadPrograms`, Section 8.2), `state` (`starting`, `working`, `needs_you`, `idle`, `stopped` or `unknown`), `title`
(at most 80 characters, no control characters), `startedAt` and `activityAt` (Section 1 times,
with activity at or after start), and `revision`. The optional `repository` is the normalized
repository name of `agentUsage.sessionDays.repository`. A summary carries no local path or
full transcript. Two optional members carry what each client shows (TH61): `promptedAt`, the time of the
newest prompt (always after the newest mark that the runner held at the prompt), absent when the runner does not know it, and `marks`, the times at which the person last settled, took back,
snoozed or woke the thread: `settledAt`, `unsettledAt`, `snoozedAt`, `snoozedUntil` and `wokeAt`, each optional.
The device keeps the marks. A daemon that reads them sends `marks` in each row, `{}` when there is none. A row
without `marks` leaves the marks of the hub as they are. `activityAt` is the time of the newest work; a mark
or a restart of the daemon does not move it. The hub keeps the later of the time that it holds and the one of the
row, and takes a time after its own clock as the time of its own clock. The daemon applies the exclusions of AIS-008 before it collects and sends the
count or rows. A malformed member refuses the batch.

The hub writes the count and rows in the push transaction. It takes the device from the
authenticated push and keys each row by that device and `runnerId`. It assigns a stable UUID to
each row. Only a strictly greater revision replaces a stored count or row. Device deletion
removes its thread data.

After commit, a push with this member gets `200 Accepted` with `agentThreads`. This receipt
contains `countRevision` as stored and `summaries` in request order, each with `runnerId`, the
hub `id` and the stored `revision`. This member can appear alongside any other optional member
of `Accepted`. A daemon clears a pending summary or count only if this explicit receipt covers
its revision. An old hub can still acknowledge the metrics batch without this receipt.

The transcript upload is separate from the metrics push. It uses daemon authentication,
requires local transcript opt-in, and acknowledges the highest contiguous stored sequence after
commit. See [agent threads, Section 6.3.1](../docs/proposals/agent-threads.md#631-th20-approved-hub-sync-contract).
An approval or transcript entry does not go in `agentThreads`.

### 4.2 Agent thread entries (TH21, R-431)

For TH30, record the first accepted summary observation in this transaction under the device/runner lock, as specified in [K10 Section 6.5](work-route.md#65-agent-threads-th30). Both ingestion paths share the same immutable observation. A row from either path still requires matching authenticated holder creation evidence before remote commands are eligible.

`POST /daemon/v1/threads/entries` takes `device`, `summary` (as in Section 4.1), and
`entries`, with 1 to 12 entries in sequence order. Each entry has a `sequence` from 1 to
2⁵³ − 1 and a normalized `content` object, at most 32 KiB as JSON. The daemon assigns
contiguous sequence numbers. On Unix, uploads require a private `thread-sync.json` in the
daemon's home with `{"shareTranscripts": true}`. Missing or invalid settings leave sharing off.
The daemon uses a private journal to keep queued entries across restarts. It discards
queued content when sharing is disabled or a thread is excluded. A placeholder can
occupy the sequence of an entry whose receipt was lost before sharing was disabled.

The daemon token determines the device. The hub locks that device, checks that its
token still works, and writes the summary and entries in one transaction. A request
that skips a sequence is `MALFORMED`. A retry can repeat stored sequences and does not
change their content. After commit, the hub returns the thread `id` and `lastSequence`,
the highest contiguous stored sequence. An upload does not refresh the device's metrics.

An entry with `"change": "state"` and `"state": "stopped"` can have the member `end` (R-989, THR-296): how the program
ended, in one fixed word. `finished`: it ended with the code 0. `error`: it ended with a different code, or the daemon ended it
because it could not work. `killed`: a signal ended it, and nobody asked for the end. `asked`: a person or a command of the hub
asked for the end. The daemon leaves `end` out when it does not know. It never sends the code, the signal or the text of an
error. A hub that does not know the member, or the word, ignores it.

## 5. Renewal (MET-013)

The daemon calls renew with its current token when fewer than 30 days remain, at most once an hour. The body is
`{}`.

`Renewed`:

```json
{ "token": "anima_daemon_…", "expiresAt": "2027-11-08T10:00:00Z" }
```

- The hub keeps the new token's hash beside the current one. The current token keeps working until the new one
  is first used, for a push or a renewal; then the current one stops working (MET-013).
- A renewal with the current token while an unused new token exists replaces that new token, so a lost response
  costs nothing.
- The daemon stores the new token (Section 2) before it uses it. If it cannot store it, it keeps the current one.
- The body of a renewal also carries a new key of the device, and the new key waits beside the new token (Section 12).

## 6. Refusals

The body of every refusal is `{ "error": "<CODE>" }` and nothing else. It never echoes a value from the request.

| Status | Code | When | Daemon does |
| --- | --- | --- | --- |
| 400 | `MALFORMED` | The body is not a valid `Batch` or `{}` by Section 4 or 5 | Drops that batch; logs the code |
| 401 | `TOKEN_REFUSED` | The token is missing, malformed, unknown, expired or revoked, or the device's metrics source is no longer `daemon` (CR-18) | Stops pushing; keeps sampling and buffering; logs once; tries again every 10 minutes and after the token store changes |
| 401 | `SIGNATURE_REFUSED` | The header `Anima-Signature` is missing or not valid, or the device has no `confirmed` key (Section 12; K10 Section 15.6) | As K10 Section 15.6 |
| 401 | `ENROLMENT_REFUSED` | Section 3 | `anima-daemon enrol` exits 1 with a fixed sentence |
| 403 | `WRONG_DEVICE` | `device` is not the token's device | As `TOKEN_REFUSED` |
| 409 | `STALE` | A screen-sharing report (Section 11) names a request that is not the device's open one, or has `request: null` without `set` | Drops that report |
| 413 | `TOO_LARGE` | The body exceeds its limit | Drops that batch; sends smaller batches |
| 404 | `NO_KEY` | A fetch (Section 9) names a key that does not exist, has no active version, or is not granted to the token's device: one answer for the three | Drops that fetch; asks again at the next answer that names the key |
| 422 | `OUT_OF_RANGE` | A point's `at`, or `containers.at`, is more than 1 hour before or more than 60 seconds after the hub's clock | Drops that batch |
| 503 | `UNAVAILABLE` | The hub cannot store now, or is busy (below) | Keeps the points; tries again |

The hub runs the push checks in this order and stops at the first refusal: the bearer (before it reads the body), the size,
the JSON, the device, the shape, the times. Every push refusal is written to the event log (source `metrics`,
severity warning) with its code, the client address and, when the token was valid, the device, and never with
the token (MET-017). A refusal with no valid token is written at most once a minute per client address, so a
flood cannot fill the event log. A refusal with a valid token, on any daemon route, is written at most once a
minute per device (CR-21). Only the event is held back: the refusal and its answer are the same.

The hub limits the daemon requests in progress (MET-017), and answers `UNAVAILABLE` to a request past a limit
before it waits for the database. That answer is not written to the event log, and the daemon keeps the batch
and tries again after its wait (Section 7).

- **Per client address:** at most 2 requests until their credential is known: an enrolment until its code
  has been looked up and exchanged, a push or renewal until its token has been looked up. All requests from one address share its 2
  turns: the node's daemon, which sends one request at a time, and an enrolment beside it. One VPN node with
  codes or bearers that are wrong cannot keep the hub busy for the others.
- **Per device:** at most one push or renewal at once, from the token lookup until the batch or renewal is
  stored or refused, so requests with one token never queue on the device's rows.
- **On the database:** at most 4 daemon requests at once, well under the hub's pool. A request waits for its
  turn in order, for at most 2 seconds, and holds it only while it looks up its credential and while it
  stores. It never holds it while its body arrives. A request whose token is valid holds its turn until its
  store ends, at most until its answer's deadline (10 seconds): so the holders of 4 valid tokens can keep the
  other daemons waiting that long.
- **Refusal events** are written after the request's turns end, at most once a minute per client address,
  or per device when the token was valid (above). When refusals of 64 client addresses have been written
  within the last minute, the refusals of further addresses are counted rather than written. The next daemon
  refusal that comes a minute or more after the first of them is followed by one event giving that count
  ("Left out N more daemon refusals from other addresses in the last minute."). No timer writes it.

## 7. Daemon buffer (MET-014)

- The daemon samples every 2 seconds and makes one point per 10-second window, ending on a multiple of 10
  seconds of its clock.
- It pushes every 10 seconds: the oldest unsent points first, at most 60 points per batch, then the next batch
  at once while points remain.
- While the hub cannot be reached (a network error, a timeout of 10 seconds, a 5xx), it keeps up to 360
  points (1 hour), dropping the oldest first, and drops any point older than 59 minutes before it sends.
- After a failure it waits 2 seconds, doubling to at most 60 seconds (2, 4, 8, 16, 32, 60, 60 seconds;
  R-312), then resumes the 10-second rhythm. Each
  wait after a failure is moved at random by up to 20 % either way (so at most 72 seconds), so daemons that
  failed together do not all try again together.

## 8. Update (ROL-008 to ROL-013, ROL-028 to ROL-032, ROL-040 to ROL-045; R-139)

The hub tells a daemon one thing: the version to have. The daemon gets the release record and its program
file from its hub, and the machine verifies them by itself (ROL-010). The fields of the release record and
its signature are not part of this contract: the release record has them (ROL-003, ROL-004; task U2 of
[daemon-and-hub-update-plan.md](../docs/plans/daemon-and-hub-update-plan.md)). To this contract the record is bytes.

### 8.1 What the daemon says

The `update` member of a `Batch`:

```json
{
  "update": {
    "target": "linux-x86_64",
    "switch": "on",
    "previous": "0.2.3",
    "busy": false,
    "last": { "version": "0.3.0", "result": "rolled_back", "cause": "no_check", "tries": 1 }
  }
}
```

- `target`: the target of the installed program: `linux-x86_64` or `darwin-universal` (OD-ROL-8). It is 1 to
  64 bytes of ASCII letters, digits, `-` and `_`. The hub reads a target of that form that it does not know as
  "no release for this machine".
- `switch`: `on` or `off`. `off` means that updates are set off at the machine (ROL-028). The hub cannot
  change it, and it tells no version to such a machine.
- `previous`: optional. The previous version that the machine keeps (ROL-017), with the rule of
  `daemonVersion` for its text. Absent means that the machine keeps none, so it cannot roll back.
- `busy`: true while the machine runs a job, a build or a job of a runner (ROL-028). A busy machine does not
  start an update; it starts when it is no longer busy.
- `last`: optional. The result of the newest try. Absent means that the machine did not try an update since
  its installation. `version` is the version that it tried. `result` is `installed`, `rolled_back` or
  `refused`. `tries` is the number of tries of that version since the operator last asked (1 or 2, ROL-032).
  `cause` is present exactly for `rolled_back` and `refused`, and is a fixed code, never text from the machine:

| Result | Cause | Meaning |
| --- | --- | --- |
| `refused` | `record_signature` | The signature of the record is not good (ROL-010) |
| `refused` | `record_mismatch` | The record names a different version, target or program (ROL-010, ROL-013) |
| `refused` | `file_mismatch` | The size or the SHA-256 of the file is not that of the record (ROL-010) |
| `refused` | `lower_version` | The version is lower than the installed one and is not the previous version (ROL-012) |
| `refused` | `not_replaceable` | The record says that the release cannot replace the installed version (ROL-041) |
| `refused` | `fetch_failed` | The record or the file did not arrive whole in 3 tries |
| `refused` | `no_space` | The machine cannot keep the new file and the previous version |
| `rolled_back` | `start_failed` | The new version failed to start 3 times (ROL-030) |
| `rolled_back` | `no_check` | 3 minutes passed with no good check (ROL-029, ROL-030) |
| `rolled_back` | `asked` | The hub told the previous version, and the machine has it again (ROL-031) |

  The hub reads a cause that it does not know as `failed`, so a newer daemon can talk to an older hub.
- A value that breaks these rules makes the batch `MALFORMED`.

### 8.2 What the hub says

The hub answers a push with 204 and no body when it has nothing to tell. When it wants the machine to have a
different version, and the batch had an `update` member, it answers 200 with `Accepted`:

```json
{ "update": { "version": "0.3.0", "again": false } }
```

- 200 and 204 acknowledge the metrics batch. A push with no optional answer member gets 204.
  For thread summaries, only the explicit `agentThreads` receipt acknowledges their revisions
  (Section 4.1).
- `threadPrograms`: beside each `agentThreads` receipt, the values of `program` that this hub takes in a
  summary (Section 4.1). Absent means `claude_code` and `codex`. A daemon sends a summary or an entry of
  another program only after the hub named that program, because an older hub refuses the whole batch. While
  only such summaries wait, the daemon sends `count` again each 10 minutes, so that a hub that was updated can
  name the program.
- `threadMarks` (TH61): 1 to 64 rows of `runnerId` and `marks`, the marks that the person made on another client
  and that the device does not hold yet. The daemon puts them in its runner when they are newer than the marks
  there, and its next summary carries the result. The hub repeats a row in each answer until a summary has marks
  that are as new, for at most 30 days; after that the marks of the device count again. The newest change wins. An older daemon ignores the member; the clients
  still show the mark, because the hub keeps it.
- `accountProfiles` (R-784): `true` in each answer that carries `accountSalt`, from a hub
  that takes more than one entry of one `source` in `agentUsage.accounts` (Section 4). A daemon keeps the
  last value with the salt; absent means false.
- `profileHandles` (R-787): `true` in each answer that carries `accountSalt`, from a hub that keeps the
  `profile` of an entry of `agentUsage.accounts` (Section 4). A daemon keeps the last value with the salt; absent
  means false, and the daemon then sends no `profile`.
- `accountSalt` (R-313, AIS-022): in each answer to a batch with an `agentUsage.accounts` member,
  the account salt of the hub, 32 bytes in standard base64. The hub makes it once, from a random source,
  and keeps it in its database; it does not change. The daemon keeps it in its state folder with the token
  of that hub and forgets it at a new enrolment. One account on two machines of one hub thus gives one key,
  and a different hub gives a different key. The salt is not a secret of a device and gives no access; it is
  in no log (LOG-007) all the same.
- `version` is the only instruction (ROL-009). The hub never sends an address, a path, a command or a file
  name. The text has the rule of `daemonVersion`; a daemon ignores an `Accepted` that breaks it.
- `again`: true only after the operator pressed "Try again" (ROL-032). The machine then sets `tries` to 0 for
  that version. With `again` false, a machine that already tried the version 2 times does nothing.
- The hub repeats the same `Accepted` with each push until the daemon reports that version in
  `daemonVersion`, or reports a `last` for it with the result `refused`, or `rolled_back` with `tries` 2.
  Thus a lost answer costs nothing, and a hub that stopped while a machine was in its check gives the update
  one more time (ROL-045).
- A version higher than the installed one is an update. A version that equals `previous` is a rollback
  (ROL-031). The machine refuses each other lower version (`lower_version`).
- The hub tells a version only to a machine whose `switch` is `on`, that is not held, and whose step of the
  rollout started (ROL-023, ROL-028). A machine that connects after its rollout gets the version of the
  newest rollout that includes it (ROL-040). When the record of that release says that it cannot replace the
  installed version, the hub tells the releases between them in order (ROL-041).

### 8.3 How the daemon gets the record and the file

Request of both routes:

```json
{ "version": "0.3.0", "target": "linux-x86_64" }
```

`ReleaseRecord`:

```json
{ "record": "<base64 of the bytes of the record>", "signature": "<the text of the signature file>" }
```

- The hub gives the record and the file of a version only to a device to which it tells that version now. A
  rollback is such a version: the hub tells the `previous` of a device only after "Roll back", and only when it
  is lower than the installed version (ROL-012). A `previous` that a device gives is no permission by itself (U11
  review). Each other request is `404 NO_RELEASE`. A daemon token is thus no way to read the release store.
- A device whose newest accepted batch has no `update` member (a daemon that cannot follow an instruction,
  ROL-044) also gets the release that the hub would tell it: the highest verified release that the hub keeps
  for the asked `target`. The hub gives it only if that version is not lower than the `daemonVersion` of the
  newest accepted batch (ROL-012); a device with no accepted batch gets none. The record is signed and the
  daemon checks it as each other release (R-908 item 4). A device whose newest accepted batch has
  `daemonBuild.updater` `anima_os` gets none (AOS-030): the image updates it.
- `record` is at most 64 KiB before base64. `signature` is at most 1 KiB of text.
- `POST /daemon/v1/update/file` answers 200 with `Content-Type: application/octet-stream`, a `Content-Length`,
  and the bytes of the file that the record names for the program `anima-daemon`. The request names no file:
  the hub selects it from the version and the target. The file is at most 256 MiB. The daemon reads at most
  the size that the record gives and stops there.
- The daemon asks for the record first, then for the file, at most 3 times each for one instruction, with the
  waits of Section 7. The answer's deadline of the file route is 10 minutes, not 10 seconds.
- The part of the daemon that makes these requests only stores the bytes. The second unit, which has no
  network access, verifies them and replaces the program (ROL-010, ROL-015). It trusts neither the hub nor
  the part that made the download.
- The limits of Section 6 apply. A file request holds the turn of its device and no turn on the database
  while the bytes go out. The hub serves at most 2 files at once. A third request waits at most 60 seconds for
  a turn, then it is `503 UNAVAILABLE`. After the first 30 seconds of a file, the hub ends the file when its rate
  is below the rate that the largest file needs in the 10 minutes of the deadline (256 MiB in 600 seconds, about
  447 KB/s). A device that stops reading thus holds no turn. While a device waits for its file or gets it, the hub
  reads it as connected (ROL-039), also when its pushes get `503` because the file holds the turn of the device
  (U11 review).

New refusal:

| Status | Code | When | Daemon does |
| --- | --- | --- | --- |
| 404 | `NO_RELEASE` | The hub does not tell that version to this device, or the device has no `update` member and the version is not the highest kept release for that target or is lower than its `daemonVersion`, or the device is updated with Anima OS, or the hub does not hold that release for that target | Drops the instruction; waits for the next `Accepted` |

### 8.4 The states of a machine

The hub makes one state for each machine from its own facts and from the last `update` member. The words are
those of the client. This table is the order of the tests: the first row that is true gives the state.

| State | True when |
| --- | --- |
| Enrol again | The daemon token of the device ended (MET-013, ROL-043) |
| Updated with Anima OS | The newest accepted batch had `daemonBuild.updater` `anima_os` (AOS-030, R-897) |
| Needs a manual installation | The newest accepted batch had no `update` member (ROL-044) |
| Set off at the machine | `switch` is `off` |
| Held | The operator holds the machine (ROL-028) |
| Refused, with the cause | `last.result` is `refused` for the version that the hub tells |
| Rolled back, with the cause | `last.result` is `rolled_back` for the version that the hub tells, or for the version that it told last |
| Waiting: not connected | The hub tells a version, and the metrics of the device are stale (MET-018, ROL-039) |
| Updating | The hub tells a version, and `daemonVersion` is not that version |
| Checking | `daemonVersion` is the version that the hub tells, and the check of ROL-029 is not complete |
| Waiting for its step | A rollout includes the machine, and its step did not start |
| Update available | The hub holds a verified release for `target` that is higher than `daemonVersion` |
| Up to date | Each other case |

The check of ROL-029 is complete for the hub when it accepted one batch with the new `daemonVersion` and a
`last` with the result `installed` for that version. The machine writes `installed` only after its own check:
the new daemon started, `anima-daemon doctor` passed, and the hub accepted one push.

## 9. Operational keys (R-147, R-148; K-E5 Section 2.1)

The hub gives a daemon the operational keys that the operator granted to its device. The daemon proves its device
with its token on each call; to be on the network is not enough. K-E5 Section 2 owns the keys, their versions and
their grants; this section is the wire.

- **What the daemon says.** The `keys` member of each `Batch` (Section 4) lists the versions in its cache. The hub
  writes them to the consumer rows of the device (`held_version`, `held_seen_at`); a key that the list does not
  name holds no version.
- **What the hub says.** When the batch had a `keys` member and was stored, the hub answers `200` with `Accepted`:
  `{ "keys": { "current": [ { "name", "version" } ] } }`, each key granted to the device that is not removed, not
  past its expiry and has an active version, with that version. A key that is not in the list is not for this
  device now. A daemon that sent no `keys` member gets no `keys` member. When the hub cannot read the keys, it
  answers `204`: the batch is stored, and the daemon changes nothing in its cache. A daemon ignores an `Accepted`
  that it cannot read, or whose list breaks the rules of `held`.
- **The fetch.** `POST /daemon/v1/keys/fetch` with the body `{ "device": "<id>", "name": "<key name>" }`. The
  checks run in the order of a renewal: the bearer before the body, the size, the JSON (`MALFORMED`), the device
  (`WRONG_DEVICE`). The answer is `200` with `FetchedKey`, `{ "name", "version", "value" }` (`value` is the
  standard base64 of 1 to 16 384 bytes), and `Cache-Control: no-store`. A key that does not exist, has no active
  version, or is not granted to the device is `404 NO_KEY`, from one lookup. Each fetch that gives a value writes
  one audit entry (`target_type` `operational_key`, action `fetch`, the name, the version and the device; never
  the value) and `fetched_version` and `fetched_at` on the consumer rows. A refusal is written to the event log as
  any refusal of a daemon route (Section 6), without the key's name.
- **What the daemon does.** After each `Accepted` with `keys`, the daemon deletes from its cache each key that is
  not in `current` and each key whose version is not the current one, then fetches each current version that it
  does not hold, and stores the cache. A failed fetch is tried at the next such answer.
- **The cache.** The daemon keeps its cache where it keeps its token (Section 2): one Keychain item on macOS, or on
  Linux the file `keys` in its folder, mode `0600`, written to a temporary file and renamed. It keeps the time of the
  last `Accepted` with `keys`. When that time is more than 7 days old, when the hub refuses its token
  (`TOKEN_REFUSED`), on a new enrolment, and on `anima-daemon key forget`, it deletes the whole cache.
- **The local reader.** `anima-daemon key read <name>` writes the cached value to its standard output, only when that
  is not a terminal, and never to a log.
- No log line, event, error text or `Debug` output of either side holds a value (LOG-007). The Rust type of a value
  is `daemon_core::wire::KeyValue`: no `Debug`, `Display` or `Clone`, wiped on drop.

## 10. Proposed amendment: installed mobile tools (TH135)

Status: **Accepted by the programme orchestrator; implementation on this branch awaits review**,
version 2, 2026-11-24 (R-455, CON-001). Sections 1 to 9 remain
unchanged. Acceptance becomes part of the shared baseline when this branch lands in `dev`. Owner: TH135 and
THR-172 in [agent-threads.md](../docs/proposals/agent-threads.md), Section 6.11;
CAP-020 to CAP-031 in [compute-plan.md](../docs/plans/compute-plan.md).
**R-455 (programme orchestrator, 2026-11-24; CON-001).**
Accept the K8 reporting amendment reviewed at `e2e07dce2`, after independent re-review
found no remaining blocking findings. This implements the already approved TH135/THR-172
inventory scope; it adds no lease authority, provisioning, download, wipe or freshness policy.
The separate K1 proposal in Section 10.3 is not accepted by this ruling. Real probe enablement
still requires implementation review; synthetic implementation and tests may proceed. (The log holds this ruling, copied on 2026-11-28: [rulings.md](../docs/rulings.md).)

### 10.1 Wire addition

Add one optional member, `inventory.mobileTools`, to Section 4. No endpoint, token,
work type or protocol version changes. Its members are `apple` and `android`, both
required. Apple contains `simulatorRuntimes` and `deviceTypes`. Android contains
`sdkPackages` and `emulator`. Each of these four members is a probe result:

- Success: `{ "state": "read", "entries": [...] }` for a list, or
  `{ "state": "read", "version": "..." }` for the emulator.
- Failure: `{ "state": "missing" }`, `unsupported`, `timed_out`, `exited`,
  `invalid_output` or `too_large`, with no `entries` or `version`.
- `missing` means the required program or SDK root was not found in the daemon's
  permitted search scope. `unsupported` means this reader does not support the host
  platform. Neither means that the computer has no installation outside that scope.
- `read` with an empty list means the complete successful probe found no installed
  entries. Failure never becomes an empty successful list. `exited` includes denied
  access and failure to start. No error message from a program is transmitted.
- An unknown state is retained as unavailable, with no usable entries, by a newer
  receiver that knows this member. Null is not an omitted member or a result.

Reuse `tools[name=xcodebuild]` for the Xcode version and its existing verdict. Do not
add a second Xcode version. A missing Xcode tool has the existing omitted-tool meaning.
No Android package is encoded as a Rust `buildTarget` or an invented tool name.

| Successful result | Entry fields (all required unless marked optional) | Bound and uniqueness |
| --- | --- | --- |
| `apple.simulatorRuntimes.entries` | `identifier`: vendor runtime identifier; `version`: runtime version; `available`: boolean reported by the platform tool | At most 128, unique by `identifier` |
| `apple.deviceTypes.entries` | `identifier`: vendor model-type identifier | At most 256, unique by `identifier` |
| `android.sdkPackages.entries` | `path`: SDK package identifier, not a filesystem path; `revision`: installed revision | At most 512, unique by `path` |
| `android.emulator` | `version`: emulator program version | One version |

Identifiers are 1 to 192 ASCII bytes of `[A-Za-z0-9._-]`. Versions and revisions are
1 to 64 ASCII bytes of `[0-9A-Za-z.+_-]`, as for existing versions. An SDK package
identifier has 1 to 192 ASCII bytes of `[A-Za-z0-9._;-]`, with nonempty semicolon-separated
segments. Only installed `platforms;...`, `system-images;...`, `build-tools;...`,
`cmdline-tools;...`, `platform-tools` and `emulator` packages are included. These are
package identifiers, not device identifiers. Lists are sorted by identifier or path
in byte order. Duplicate keys or invalid fields fail that probe as `invalid_output`.
A result over a list bound fails as `too_large`; it is not silently truncated.

The complete encoded `mobileTools` member is at most 256 KiB. The existing batch
body limit still applies. A sender checks both before enqueueing a batch; it must
not drop existing metrics to fit this member. If the combined batch exceeds 512 KiB,
send the metrics without the whole inventory, retain the complete pending inventory,
and send it in the next fitting batch with fewer or no metric entries. Do not mark
inventory announced until its delivery succeeds; retries retain the complete snapshot.
Never omit only `mobileTools` from a present inventory to make space, since that clears
stored mobile state. Keep at most one pending complete inventory snapshot, replacing it
only with a newer complete snapshot under the announcement rules. If the complete
inventory cannot fit even alone, report a bounded local delivery failure, keep metrics
flowing and do not announce it; do not truncate fields or send an invalid oversized body. If this member exceeds its own bound,
it sends all four results as `too_large`. A receiver rejects a malformed known
member with `MALFORMED`, using Section 4's existing retry behaviour.

### 10.2 Collection, absence and compatibility

The proposed collector uses the existing CAP-027 schedule and inventory announcement
rules. A present `mobileTools` replaces the complete previous mobile-tools snapshot
in the inventory transaction, including failures. It never merges old successful
entries into a failed result. An absent whole `inventory` still means unchanged.
A present `inventory` without `mobileTools` clears a previously stored mobile-tools
snapshot to unknown: an older daemon must not leave stale positive capabilities
behind after a downgrade. The hub records receipt time with the snapshot; it does
not trust a device-supplied observation time.

An older hub ignores the optional member under Section 1. An older daemon sends none;
a newer hub treats its mobile inventory as unknown. No acknowledgement of this member
is needed. Its presence signals inventory-reader support only, not permission or
ability to execute device work. TH133 still owns the K10 execution capability and
its refusal rules; inventory must never stand in for that capability.

Apple probes use fixed read-only arguments for simulator runtimes and device types,
for example `xcrun simctl list runtimes -j` and `xcrun simctl list devicetypes -j`.
They must not list simulator instances. They use the existing developer-tools check
before invoking Apple's placeholder programs. A non-macOS host reports `unsupported`
for both Apple results. Recorded aggregate `simctl list -j` fixtures may be parsed
in tests, but their `devices` member must never enter the inventory.

Android collection reads installed package metadata only, with a bounded reader of
SDK package manifests, or a fixed installed-only tool command proven not to contact
the network or change the SDK. It does not read personal SDK preferences or accounts.
SDK root discovery and the exact offline adapter must be reviewed with implementation;
no arbitrary path, command or probe is supplied by the hub. An unimplemented platform
reports `unsupported`, not an empty inventory. The emulator version uses fixed version
arguments. Each complete probe result has a 5-second wall-clock deadline covering
root discovery, traversal, file opens, reads, parsing and child processes; each child
also retains the existing process-group cleanup. Bound discovery to 4,096 directory
entries and 512 regular manifest files, with a maximum depth of 8 below the reviewed
SDK root. Do not follow symlinks or accept nonregular files; open/read operations must
remain confined to that root despite concurrent path replacement. The implementation
review must prove cancellation or bounded isolation of blocked filesystem operations,
not only a timer around a still-running worker. Collection input is capped at 1 MiB
per result, including all package manifests for that result. Exhausting discovery,
file-count, depth or byte bounds maps to `too_large`; the whole-result deadline maps
to `timed_out`; enumeration, open or read failures map to `exited`. A failure anywhere
in a probe invalidates that entire result, never a successful partial list; sibling
probe results remain independent. A deadline, oversized input or malformed output yields its fixed failure
state. A process environment must not allow installation, licence acceptance or
credential access. These bounds apply only to the added probes, not to existing probes.

No downloads, SDK installation, network catalogue query, simulator creation or boot,
AVD listing, phone discovery, enrolment, lease action or service change is part of
collection. No local probe was run to prepare this proposal.

### 10.3 Consumers and placement

The implementation path is the daemon-core typed parser and wire, the bounded daemon
reader, then the hub inventory validation and store. CAP-030 owns the read surface:
any schema addition needs its own CON-001 approval, followed by `anima capability list`
and `anima_capability_list` before a client surface (CMD-030). The K8 ruling alone does not
approve a K1 change; Section 10.4 records its separate acceptance. TH133 owns that read surface alongside its lease
contracts. Its explicit read deliverable is an optional typed mobile snapshot
on existing `DeviceCapabilities`: the four probe states and bounded result fields above,
plus hub receipt time. Extend the existing capability query, `anima capability list`
and `anima_capability_list`; no new root operation or selector is required. TH135 cannot
claim a complete production consumer until this K1 amendment and those callers exist.

Placement can use an available installed Apple runtime identifier/version and an
installed device-type identifier as candidate facts. It cannot infer that every
runtime supports every type: compatibility and execution capability are separate
checks owned by the device preparation work. For Android, an installed
`system-images;<platform>;<tag>;<abi>` package identifies a candidate image; the platform,
tag and ABI must match the request and the host's supported execution path. An
installed SDK platform alone is not an installed emulator image. An emulator version
alone does not prove hardware acceleration or a successful boot. Missing, unsupported
or failed probes supply no positive eligibility evidence. Existing online, capacity,
permission and K10 capability checks remain necessary; this proposal adds no lease,
queue, freshness threshold or download policy.

This is last reported installed inventory, not verified-current readiness or a catalogue of models or images that could
be downloaded. Receipt time is not observation time: buffering and retries may delay
a snapshot. No numerical freshness policy is added here. An unavailable installed Apple runtime remains visible with
`available: false` and is not positive placement evidence. The device-type list is
a vendor type catalogue shipped with the installed tools, not proof that a compatible
runtime is installed. No consumer may label either list as devices ready to lease.

Only the fields above leave the machine. No filesystem paths, UDIDs, serial numbers,
AVD names, running-device state, personal simulator names, sessions, accounts, licences,
tokens, raw stdout or stderr are retained or logged (LOG-007). Unrecognised source
fields are discarded. Tests use synthetic or sanitised recorded outputs and prove
missing tools, empty success, unavailable runtime, failure replacement, bounds and
old/new peer compatibility. Real-platform checks remain human checks; fixtures do
not prove a local SDK installation, offline tool behaviour or device readiness.

### 10.4 Accepted K1 read surface (implementation awaits review)

**R-456 (programme orchestrator, 2026-11-24; CON-001).**
Accept the additive K1 read contract reviewed at
`2e49e0a8d0568a2a5b0b01ed3d2dc3bd59b448a7`, after independent re-review closed the
older-hub compatibility finding with no remaining actionable contract findings.
This ruling implements the existing TH135/THR-172 inventory scope through TH133's
read-surface ownership. It adds no lease, provisioning, download, wipe, authority or
freshness policy. The shared baseline changes when this branch lands in `dev`.
Implementation may proceed in hub API, CLI and MCP order; the schema and callers
are not implemented by this documentation ruling. Implementation review must verify
all GraphQL errors before the existing error reader selects its first error, so mixed
failures cannot trigger the compatibility retry. (The log holds this ruling, copied on 2026-11-28: [rulings.md](../docs/rulings.md).)

The following additive SDL belongs in `contracts/schema.graphql` under TH133.

```graphql
extend type DeviceCapabilities {
  mobileTools: MobileTools
}
type MobileTools {
  receivedAt: DateTime!
  apple: AppleMobileTools!
  android: AndroidMobileTools!
}
type AppleMobileTools {
  simulatorRuntimes: SimulatorRuntimeInventory!
  deviceTypes: SimulatorDeviceTypeInventory!
}
type AndroidMobileTools {
  sdkPackages: AndroidSdkInventory!
  emulator: AndroidEmulatorInventory!
}
enum MobileInventoryState {
  READ
  MISSING
  UNSUPPORTED
  TIMED_OUT
  EXITED
  INVALID_OUTPUT
  TOO_LARGE
  UNKNOWN
}
type SimulatorRuntimeInventory {
  state: MobileInventoryState!
  entries: [SimulatorRuntime!]
}
type SimulatorRuntime {
  identifier: String!
  version: String!
  available: Boolean!
}
type SimulatorDeviceTypeInventory {
  state: MobileInventoryState!
  entries: [SimulatorDeviceType!]
}
type SimulatorDeviceType {
  identifier: String!
}
type AndroidSdkInventory {
  state: MobileInventoryState!
  entries: [AndroidSdkPackage!]
}
type AndroidSdkPackage {
  path: String!
  revision: String!
}
type AndroidEmulatorInventory {
  state: MobileInventoryState!
  version: String
}
```

`mobileTools` is null when no mobile snapshot is stored. `receivedAt` is the hub's
receipt time of that snapshot, not a device observation time. It must not use the
batch's metric time. A `READ` list has non-null `entries`, including `[]` for an empty
success; every other state has null `entries`. The same rule applies to the emulator's
`version`. Unknown wire states become `UNKNOWN`. Bounds, order and meaning are exactly
Section 10.1; this proposal adds no model names, identifiers of instances or raw text.

The existing `capabilities(tool: String, buildTarget: String)` query selects the new
field and every nested field above. Its arguments, authorization and filters do not
change. `anima capability list --json` includes `mobileTools` as returned by that query.
The table adds a `MOBILE TOOLS` column: the four named states, successful list counts
and the emulator version, followed by the receipt time. It says "last reported";
it never says "ready" or equates `READ` with permission to run device work.
`anima_capability_list` keeps its existing inputs and `{ devices, count }` response;
each device includes the same typed `mobileTools` value, without stringifying it or
adding a new operation. Failure states are fixed codes, with no speculative install
or repair command. The existing Xcode tool entry is unchanged.

Old queries keep their current result. CLI and MCP must retain capability listing on
older hubs. Their shared fetch path uses two fixed selections: the new complete selection
and the existing legacy selection with no `mobileTools`. Negotiate support by first trying
the new read query. Only a response consisting entirely of uncoded GraphQL validation
errors that identify the unknown field `mobileTools` on `DeviceCapabilities`, with no
returned data, permits one retry using the legacy selection. Match the field and type
exactly, not a generic unknown-field error. Explicit authorization/error codes, transport
failures, malformed responses and unrelated or mixed GraphQL errors remain failures;
they never trigger fallback. A failed legacy read remains an error too. Do not cache this
result across hubs, account changes or later independent calls; a later call can discover
an upgraded hub. Neither query changes authorization, filters or paging behavior.

On the legacy path, normalize each device to `mobileTools: null` in CLI JSON and MCP,
while preserving every other existing field and the existing response envelope. The
human table says "Not reported" for mobile tools; it must not say missing, unsupported,
empty, or ready. This means the hub cannot report the snapshot, not that the device lacks
SDKs. New-query null has the same output. Regression tests must cover exact unsupported
field fallback, new-hub populated/null snapshots, unchanged filters, and no fallback for
auth, transport, unrelated or mixed failures. No upgrade requirement or broad retry is
introduced.

## 11. Screen sharing on Linux (LVS, R-475)

Accepted by R-475 (operator, 2026-11-28; CON-001). The text of this section is Section "Interfaces",
"K8 Section 11", of [linux-screen-sharing-plan.md](../docs/plans/linux-screen-sharing-plan.md), which owns
LVS-001 to LVS-010. In short: the `screenSharing` member of `Accepted` asks the daemon to set up krfb, and
`POST /daemon/v1/screen-sharing/vnc` gives the hub the outcome and, with `set`, the VNC password.

## 12. The key of a device (task W7)

Accepted by R-750 (operator, 2026-12-05; CON-001; OD-W55). K10 Section 15
([work-route.md](work-route.md#15-the-key-of-a-device-version-07-task-w7)) owns the rules: where the key is kept, the
states of a key, the signed text, the replay window, the rotation, the loss and what a device with no `confirmed` key
gets. This section holds the messages of K8 only.

| Value | Format | Hub keeps | Lifetime |
| --- | --- | --- | --- |
| Device key | ES256 (ECDSA P-256, SHA-256). The private part never leaves the machine (K10 Section 15.3) | The public part, as base64url of the DER SubjectPublicKeyInfo, and its key identifier (the base64url of its SHA-256) | Until the next renewal of the token, a loss or a removal |
| Identity of the hub | A UUID that the hub makes one time | In its database | The life of the hub |

**The member `key`.** The enrolment and the renewal carry it, and the route `POST /daemon/v1/device-key` carries it
with the member `device`:

```json
{ "algorithm": "ES256", "public": "<base64url of the SubjectPublicKeyInfo, DER>", "kind": "hardware", "proof": "<base64url of r and s, 64 bytes>" }
```

- `kind` is `hardware` or `file` (K10 Section 15.3).
- `proof` is the signature of the text `anima-device-key-v1 enrol` and the code, for the enrolment; of the text
  `anima-device-key-v1 add`, the device and the identity of the hub, for the route `POST /daemon/v1/device-key`; and of
  the text `anima-device-key-v1 renew`, the device and the identity of the hub, for the renewal. The parts are joined
  with a line feed.

**`Enrolled`** gains the member `hub`, the identity of the hub:

```json
{ "device": "0192f5c4-…", "deviceName": "pop-os", "token": "anima_daemon_…", "expiresAt": "2027-11-08T10:00:00Z", "hub": "0192f5c4-…" }
```

The daemon keeps it with its token.

**`POST /daemon/v1/device-key`.** The body is `{ "device": "<device>", "key": { … } }`. The answer `DeviceKeyState` is
`{ "hub": "<UUID>", "state": "waiting" }`, or `"confirmed"` for the first key in the first 7 days (K10 Section 15.4).
This route takes the token alone, also from a device that has a `confirmed` key, so a daemon that lost its key can give
a new one (R-813; K10 Section 15.7). The hub does not check a signature on this route. A key that it adds is
`waiting` until the operator confirms it, other than the first key in the first 7 days, and it never replaces a
`confirmed` key by itself (K10 Section 15.4). The two routes of the update take the token alone from a device with no
`confirmed` key; from a device with a `confirmed` key they also need the signature. The answer gives a device that
enrolled before Section 12 its value of `hub`.

**The renewal.** The body is `{ "key": { … } }` in place of `{}`, and the request is signed by the current key. The
hub keeps the new key beside the new token (K10 Section 15.7).

**`Accepted`** gains the optional member `rotateKey` (`true`) when the operator asked for a rotation at once. The daemon
then renews at once, with a new key. The hub repeats it until a renewal with a new key arrives.

**`Accepted`** also gains the optional member `hub`, the identity of the hub (R-812). The hub gives it in each
`Accepted` of a device with no `confirmed` key. A daemon that does not know the identity of its hub (one that enrolled
before Section 12) keeps the first value that it gets, and then gives its key to `POST /daemon/v1/device-key` with the
proof above. A value that the daemon already keeps is not replaced.

**The header `Anima-Signature`** is on each request after the enrolment, of each route of this contract other than
`POST /daemon/v1/enrol`. Its form, the signed text and the replay window are in K10 Sections 15.5 and 15.6. The hub
checks the bearer, then the signature, then the body. A refusal is `401 SIGNATURE_REFUSED` (Section 6).

**What a device with no `confirmed` key gets** from K8 (K10 Section 15.8): the push stores metrics, but the hub keeps
no `agentThreads` summary, no entry of `POST /daemon/v1/threads/entries` and no result of
`POST /daemon/v1/screen-sharing/vnc`; the renewal and `POST /daemon/v1/keys/fetch` get `401 SIGNATURE_REFUSED`.

## 13. The agent sessions of a node (TH200; THR-286 to THR-288; R-767; R-769)

The hub keeps a reference to each agent session of a node, also a session that Anima did not start. The content of a
session (prompts, replies, tool input and output) stays on the node. A person reads it through the hub, from the node,
while the node is up; the hub passes it through and keeps none of it. This section does not change Sections 4.1 and
4.2: the hub still keeps the summaries and the entries of the threads of a device whose switch of OD-THR19 is on
(THR-012, OD-THR139).

### 13.1 The references (`sessionReferences`)

`Batch` gains the optional member `sessionReferences`:

```json
"sessionReferences": {
  "revision": 7,
  "sessions": [
    { "program": "claude_code", "id": "6f0c2d9e-3b1a-4c55-9e7d-2a8b4c6d8e10",
      "repository": "github.com/example/anima", "title": "Fix the sign-in page",
      "startedAt": "2026-11-07T22:14:03Z", "activityAt": "2026-11-08T09:58:41Z" }
  ]
}
```

- `revision`: an integer from 1 to 2⁵³ − 1. The daemon keeps it across restarts and makes it greater each time its
  list changes.
- `sessions`: the whole list of the node, 0 to 256 rows: the sessions with the newest `activityAt` when the node has
  more. Each row: `program` (`claude_code` or `codex`); `id`, the identifier of the session in its program, 1 to 64
  bytes of `[0-9A-Za-z_-]` (as `agentUsage.sessionDays.id`); the optional `repository` (the K8 `repository` rule of
  Section 4.1); `title`, at most 80 characters with no control character, which the daemon cleans and caps
  (OD-THR13); `startedAt` and `activityAt` (Section 1 times, activity at or after start). No two rows have the same
  `program` and `id`. A row holds no prompt, reply or tool text, and no path.
- A malformed member refuses the batch (`MALFORMED`).

The hub writes the list in the push transaction. Only a strictly greater `revision` replaces the stored list of the
device, and then the list replaces it whole: a session that is not in the list is removed. A reference keeps its hub
`id` while its `program` and `id` stay in the list. An absent member leaves the stored list as it is. Device deletion
removes its references.

After commit, a push with this member gets `200 Accepted` with `sessionReferences`: `{ "revision": <stored revision> }`.
The daemon sends its list again with each push until an answer names its revision or a greater one.

### 13.2 The read of a session

The daemon listens on no port. It asks the hub for reads with a long request, as it asks for the remote commands of
K10 Section 6.5.

**`POST /daemon/v1/sessions/reads`.** The body is `{ "device": "<device>" }`. The hub holds the request for at most 25
seconds. When a person asks to read a session of this device, the hub answers `200` with `SessionReads`:

```json
{ "reads": [ { "read": "5f0c…", "program": "codex", "id": "019a…", "after": "120" } ] }
```

with 1 to 4 reads. `read` is a random UUID that names the read. `after`, when present, is a sequence as text: the
daemon gives the entries after it; when it is absent, the newest entries. When no read comes in 25 seconds, the hub
answers `204`. The daemon asks again at once after an answer, and after 5 seconds after a failure. At most one such
request of a device is open at once; a second gets `503 UNAVAILABLE`.

The hub counts a device as up for reads while it holds a request of this route, and for 35 seconds after the start of the last one. A
read of a device that is not up ends at once with the state `NODE_DOWN` (K1 `AgentSessionReadState`), and so does a
read that gets no content within 15 seconds.

The daemon holds this request also while the switch of OD-THR19 is off on its computer (R-769). It then
answers each read with the state `not_shared` and no entries, and it reads the switch before it opens any session file.
So a person learns that the content stays on that computer (K1 `NOT_SHARED`), not that the node is down. The daemon
reads the switch again for each read. This design adds no member to a push and no column to the hub: the hub does not
store the switch, so it cannot give a state that the switch no longer has, and a node that is down is still `NODE_DOWN`.
No content moves: a `not_shared` answer has only the device, the read and the state.

**`POST /daemon/v1/sessions/content`.** The body is `SessionContent`:

```json
{ "device": "<device>", "read": "5f0c…", "state": "read", "more": false,
  "entries": [ { "sequence": 121, "content": { "change": "said" } } ] }
```

- `state`: `read`; `gone` when the node no longer has the session; or `not_shared` when the switch of OD-THR19 is off
  on the node. With `gone` or `not_shared`, `entries` is empty and `more` is false.
- `entries`: 0 to 64, `sequence` strictly increasing from 1 to 2⁵³ − 1, and greater than `after` when the read had one;
  each `content` a JSON object of at most 32 KiB as JSON, with no NUL in a string or a key: the normalized entry form
  of Section 4.2.
- `more`: true when the node has entries after the last one.

The hub answers `204` when it takes the content, and also when no read of this device waits for it (a read that ended,
or a read of a different device); it then drops the content. A body that breaks a rule gets `400 MALFORMED`, and the
read that it names ends with the state `UNAVAILABLE`.

The hub keeps the content only in memory, until the answer of the GraphQL read is written: in no table and no log. The
buffer of the body is wiped when it is dropped, and a refusal never echoes the body (Section 6). The hub waits for at
most 16 reads at once, and at most 4 of one device; a further read ends with the state `UNAVAILABLE`.

## 14. The copy of a sign-in (TH204, TH205; THR-264; R-770)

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
  file (R-767 leaves this not verified; this draft does not read the Keychain); and each program of a daemon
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

OD-THR146 is (A) (R-770): before step 1 of K10 Section 15.11 is built, both routes take the
daemon token alone, on devices that the operator owns alone, as R-460 permits for the starts of threads; after it,
both routes need the signature of Section 12, as `POST /daemon/v1/keys/fetch` does.

## 15. Keep awake (R-939)

A person sets on the page of a device when its computer stays awake. The daemon does it, so no desktop application must run
and nobody starts a command by hand.

A daemon that takes the setting sends its state in each batch, also before the hub told it a mode:

```json
{ "keepAwake": { "state": "held" } }
```

- `held`: the computer does not sleep when it is idle.
- `held_idle`: Linux only. The system lets the daemon hold only the idle sleep of the system; a desktop session can
  still make the computer sleep.
- `off`: the mode is `never`, or the daemon does not know a mode yet.
- `on_battery`: the mode is `on_mains` and the computer runs on its battery.
- `power_unknown`: the mode is `on_mains` and the daemon cannot read where the power comes from. It does not hold.
- `unavailable`: the system refused the hold, or its program is missing. The daemon tries again.
- `unsupported`: the daemon cannot keep this kind of system awake (Windows, and the container of a hosted hub).

A state that the hub does not know, or a member of a different shape, is read as absent; the rest of the batch counts.

The hub answers each accepted batch that has the member with 200 and the mode in `Accepted`. A batch with no such member
gets none, so an older daemon still gets 204:

```json
{ "keepAwake": "on_mains" }
```

- `never`: the daemon does not hold the computer awake.
- `on_mains`: it holds while the computer has mains power. A computer with no battery always has mains power.
- `always`: it holds also on the battery.

The mode is the one that the person chose. With no choice it is `on_mains` for a device that hosts applications, and
`never` for each other device. A device hosts applications when it asked for that work with its applications switch on
(K10) in the last 2 minutes and the operator did not switch its work off in the hub.

The daemon ignores a mode that it cannot read and keeps the rest of the answer. It keeps the last mode while the hub does
not answer, until the daemon ends. It reads the power source again at least each 30 seconds, and starts the hold again when
its program ended.

The hold is one of the running system only: on macOS `caffeinate -i -w <process of the daemon>`; on Linux
`systemd-inhibit` with `sleep:idle`, or with `idle` alone when the system refuses the first. It changes no sleep setting,
needs no administrator, lets the display sleep, and ends with the daemon. It does not stop the sleep of a laptop whose lid
closes.

### Optional device location (D18-ATLAS-REPORTS)

A batch may include location with at (UTC instant) and fix, either null to withdraw or
an object with latitude, longitude and accuracy (metres). It belongs only to the device
authenticated for the batch. Omission makes no change. Ignore reports over five minutes
old, more than a minute ahead, out of range or older than the stored report. No history.

A fix may include source (system by default, gps, cloud or network). For cloud and
network estimates accuracy represents a regional scale for display, not a measured
error bound. Clients show these as approximate. No public IP is included in a fix.

### Automatic approximate location (D18-ATLAS-AUTO)

An updated enrolled reporter advertises `X-Anima-Estimate: 1` on a metrics push.
The successful 200 response includes `requestEstimate`. True requests one estimate
when the device has no opt-out and no fresh fix. Estimates refresh after three
minutes. Measured fixes defer estimates for four minutes.
False or absence grants no lookup. Legacy requests keep their existing response.
The device uses a known cloud region first, otherwise IP Guide over HTTPS using
its public egress IP. No credentials, device names or coordinates go to that service.
A lookup runs off the metrics path. Retry failures at most once a minute after
another grant. Attach the result to a subsequent push. The hub drops late estimates
for opted-out devices and protects fresh measured observations. System location and
GPS remain opt-in. An old reporter cannot start automatic lookups by itself.

### Expired desktop enrollment (TH232)

The signed-in desktop checks its own unique local device after the normal
channel and opt-out checks. The `recoverExpiredDaemon(deviceId: ID!)` mutation
requires a login or browser session of a human operator. Under the device
lock it returns null if there is no daemon row, a current or next token still
works, or a previous code is still usable. For an expired row only, the hub
issues the ordinary one-use enrollment code with the same audit entry.
The shell installs with that code for the same device. An expired token
never authenticates a request. The ordinary pre-expiry renewal is unchanged.
An older hub can refuse recovery without triggering unconditional enrollment.

When the update of the daemon at the start of the application left no daemon
running (HMD-055), the desktop calls `enrolDaemon` one time for that device. It
does so only while `Device.daemonVersion` has a value: a revoked daemon has no
row and no version, so a revoke is never undone by the application.

A signed-in desktop observes the automatic enrollment preference for its
current hub. Turning it on runs a fresh local check. Turning it off or
signing out cancels pending retries and prevents later create, code and
install calls from the old attempt. A shell call already in progress can
finish before the next attempt. Only one attempt can install at a time.

The Link key must identify one record and no other key may hold the same
normalized address. Each invitation checks its own key before concurrent
requests share an add. If Link is late, the desktop keeps a recovery code
in memory only for the bounded startup attempts on that same device.
It discards the code when the attempt ends or the user leaves.

On the local device the confirmed Unenroll action checks ownership again,
saves the opt-out and asks the hub to revoke the daemon. A failure to
confirm revocation leaves automatic enrollment off and displays a retry
message. The action preserves files, Link membership and the device record.

### Optional storage observation (MET-037, WS-04)

R-894 permits the optional `storage` member of a Section 4 batch.
Here is one observation.

```json
{
  "storage": {
    "sampledAt": "2026-12-16T00:00:00Z",
    "dockerMount": "/data",
    "folders": [
      { "path": "/data/builds", "mount": "/data", "bytes": 4194304 },
      { "path": "/cache", "mount": null, "bytes": null }
    ]
  }
}
```

Unix and Windows daemons advertise `x-anima-storage: 1` on a push. The authenticated
response carries `storageFolders: { "selected": null }` by default (R-892).
The daemon waits for this field before scanning. An absent field does not change
the last received choice. Null means all discovered folders, an empty array
pauses folder measurements and one to ten distinct IDs select only matching
folders. IDs are lowercase hexadecimal SHA-256 of the exact UTF-8 path bytes.
The daemon matches locally and never opens a path from a hub response. Unselected
folders remain available for selection with null mount and byte count. Docker
mount detection is independent. A changed selection schedules a fresh scan.

With no configuration file, the daemon discovers existing directories on each
scan. Linux checks `/var/log`, `/var/cache`, `/srv`, `/opt`, `/usr/local`, `/data`,
`/var/www`, `/var/lib`, `/home` and `/root`. macOS checks `/private/var/log`,
`/private/var/db`, `/Library/Caches`, `/Library/Application Support`, `/Applications`,
`/opt`, `/usr/local` and `/Users`. Windows checks user, program, data and log
directories on drive-letter volumes and skips reparse points. K8 represents
a drive as `/C:` and its folders as `/C:/Users` and so on. On a Mac a directory
on the APFS data volume can name `/System/Volumes/Data` as its mount after
the device numbers match, even when that path is outside its lexical parents.

The signed-in person can also browse folders without a file (R-891-browser).
K1 `Device.storageDirectory(parentId, offset)` queues one request per device for
up to 22 seconds. A null parent starts at the root. The next accepted push can
carry `browseFolders` with a unique ticket, the parent ID or null, and the offset.
The Unix daemon answers on the same authenticated push route with a separate
body containing `device` and `storageDirectory`. Its value is either `"poll"`
or `{"reply":{"ticket":"…","page":{"parent":"/","children":["/srv"],"more":false}}}`.
A null page means unavailable. The hub checks the token, device, signature as
for metrics, ticket and page shape. This exchange never stores metrics. Its
200 response may carry the next request. During browsing the daemon polls once
a second until 30 idle polls. No browser session requires an SSH connection.

Pages list up to 48 sorted direct subdirectories. The daemon skips links, files,
invalid names and the trees under `/proc`, `/sys` and `/dev`. A listing stops at
100,000 entries or four seconds between reads. The daemon maintains a private,
bounded index of up to 2,048 recently offered paths, retaining selected entries.
The hub keeps up to 8,192 recent device-scoped labels for selection, eligible for
30 minutes. K1 exposes the effective `folderIds`, the underlying `savedFolderIds`
and matching `folderPaths`. Saving an empty array pauses and preserves the choice.
Restore it by saving the underlying IDs, or null for automatic. K8 may include
`recovery` alongside `selected` (R-893). Each of up to ten
chains has one SHA-256 ID per successive path prefix, at most 64, ending at a
selected ID. A missing index entry is resolved by enumerating local directories
from the root and matching each prefix in order. No path crosses back to the device.
Selected custom folders take precedence over overlapping automatic candidates.
Every walk reopens components without following links. Neither root itself nor a
path supplied by a client is accepted for measurement.

An optional private `storage-folders.json` next to `daemon.json` replaces the candidates.
The owner can create it with mode 0600 and a JSON array such as
`["/data/builds", "/cache"]`. There is no remote path input. The file may contain
at most 16 KiB. Use up to ten distinct,
non-overlapping absolute paths, excluding the root. A path is at most 1024 UTF-8
bytes, without control characters, empty components, dot or dot-dot components.

The first scan follows the first policy response. Subsequent scans run every 15 minutes on a
separate worker with a 12 minute budget divided across enabled folders and
64 directory levels. The walk yields every 100,000 entries and continues with
the same open iterators. A policy change cancels further reads between entries. A blocked scan cannot start another one. The measure is
allocated regular file blocks in bytes. The walk skips symlinks. A failed read,
multiple hard links to a file, a mount boundary or a reached limit leaves bytes
null. A missing mount also requires null bytes. A known mount is an ancestor or
the folder itself. Only integer byte counts between zero and 2^53 are valid.

On Linux the daemon checks the local system dockerd process, mount namespace
and its open volume metadata database to identify the Docker data mount.
On macOS and Windows, use a nonempty Docker Desktop backing image in the
standard per-user location. Conflicting volumes or missing evidence leave
the mount null. A backing image indicates storage, even if Desktop is stopped. The daemon never asks the
Docker socket. Docker totals remain separate from file system allocation.

The hub uses the observation only after accepting the authenticated device batch.
A missing report leaves the last accepted report intact. A structurally parsed
report outside the path or size limits, at least 30 minutes old or over 60 seconds
ahead is ignored. Only a newer observation replaces the current one, including
an empty folder list. K1 exposes the current observation at `Device.storage.report`
only for daemon metrics. It expires 30 minutes after sampling. A hub restart clears
this in-memory observation until the next scan. There is no history or new K2 table.
