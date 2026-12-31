# K12 — The runner of the hub: the service, and the channel between the hub and the runner (approved, CON-001)

Status: **approved** (R-772, the operator, 2026-12-08, with OD-THR159 B). Task TH214 adds the service to
[deploy/compose.yaml](../deploy/compose.yaml), TH215 moves the K1 text below into [schema.graphql](schema.graphql), and
TH215 and TH216 build the channel. TH214, TH215 and TH216 are built; the start of a run waits for TH193 and TH210.
Section 14 lists the corrections of this text that the build found (R-772).

Number: K12 is the next free number after K11 ([compute/model-work.md](compute/model-work.md)). K9 is reserved for the
link ([s6-spec-delta.md](../docs/plans/one-click/s6-spec-delta.md)).

Owner: Section 6.15.3 of [agent-threads.md](../docs/proposals/agent-threads.md). That section holds the reason, the
threat model, the rules for logs and for concurrency, and the decisions OD-THR153 to OD-THR159 (R-772). Each line of this
text that comes from one of them names it.

From: R-771 (the operator, 2026-12-08: "Separate runner container"), approved by R-772. The ruling answers the Critical finding
of the security read TH198: a run and the install script of a vendor would run as the hub user (10001) in the hub
container (`crates/hub/src/fleet/bots/runner/install.rs`, `runner/home.rs`; `USER 10001` in
[deploy/hub/Dockerfile](../deploy/hub/Dockerfile)). That container reads `anima_key`, `database_url`, the R2 keys, the
updater key (group 10001) and the socket of the VPN broker, which admits user 10001. This text also answers design
finding 5 of the same read: the life of a copied sign-in.

Requirements: THR-010 (its exception for the runs of bots, R-766, and for sessions on the hub, OD-THR151),
THR-264, THR-271, THR-272, THR-275, THR-290, BOT-020 (its exception), BOT-031, BOT-060 to BOT-063, LOG-007, MCP-004,
SEC-004, DB-001, CQ-021. K8 Section 14 ([agent-sign-in-copy.md](agent-sign-in-copy.md), approved by R-770)
carries a sign-in from a node to the hub. This text carries it from the hub to the runner, and back after a refresh.

## 1. Terms

| Term | Meaning |
| --- | --- |
| Runner | The service `runner` of Section 2: a container beside the hub, with its own image, users and volume. |
| Supervisor | The process `anima-runner` in the runner. It holds the channel. It starts, stops and cleans each run. |
| Run | One process tree of one thread on the hub: the run of a bot (THR-264), a worker of that run (THR-272), or a session on the hub (OD-THR151). |
| Slot | A place for one run. The runner has `ANIMA_RUNNER_SLOTS` slots (Section 9). Each slot has its own user. |
| Run user | The user of one slot (Section 2.2). A run never holds a capability. |
| Home of a run | A folder in the memory file system `/runs` that only the run user can open. It holds the login file. It is deleted at the end of the run (Section 7). |
| Workspace of a run | The worktree of THR-271, in the volume of the runner, that only the run user can open. |
| Channel | The one connection between the hub and the supervisor (Section 4). |

## 2. The runner service

### 2.1 The image

`deploy/runner/Dockerfile` builds `anima-runner:<version>` from the same commit as the hub image, with the same
pinned Debian base.

- It holds: the program `anima-runner`, `ca-certificates`, `git`, `bash`, `curl`, `tar`, `gzip`, `xz-utils` and
  `coreutils`, and nothing more. `curl` and `bash` are there because the vendor scripts of BOT-062 use them.
- It holds no vendor program: no `claude`, no `codex`, no `node` (BOT-031). A test of TH214 lists the files of the
  image and fails when one of them is present.
- The catalogue of recipes (BOT-040, BOT-060) is compiled into `anima-runner`. The runner does not get a recipe from
  the hub or from the network. The hub names a program; the runner installs the version of its own catalogue
  (Section 6).
- The hub image does not change in this text, except that it holds no code that writes a login file or starts a
  vendor program (TH217).

### 2.2 Users and capabilities

| User | ID | Holds |
| --- | --- | --- |
| Supervisor | 10003, group 10003 | The channel, the runner token, the plain sign-in of a run while it starts (Section 7.2). |
| Install | 10004, group 10004 | The folder `programs/` of the volume. It runs the vendor scripts (BOT-063: no root). |
| Sign-in | 10005, group 10005 | The home of one sign-in of the hub itself (Section 8.4), mode `0700`, while it is open. |
| Run users | 10100 to 10163, each with a group of the same number | One slot each. The slot `n` (from 0) uses 10100 + `n`. |

No file of Anima uses these IDs today. The host user `anima-probe` is 10002 (VP-13), and the route proxy is 10002.

The container starts as the root user of the container, with `cap_drop: [ALL]` and `cap_add: [SETUID, SETGID, KILL]`
(OD-THR155). Before it reads a file or opens a socket, `anima-runner` sets `PR_SET_KEEPCAPS`, changes to 10003:10003
with no other group, keeps only those three capabilities, and sets `PR_SET_DUMPABLE` to 0. So the supervisor is not
root, and no process of a run user can read its memory or `/proc/<pid>/environ`. A run starts as its run user: the
child clears each capability set (also the ambient and the inheritable sets) before it starts the program, so the
program holds none. `no-new-privileges` stays on. A run cannot become the supervisor or root.

### 2.3 The service in `deploy/compose.yaml`

```yaml
  runner:
    <<: *hardened
    # no `profiles`: OD-THR159 B, the runner starts with each deployment
    image: anima-runner:local
    build:
      context: ..
      dockerfile: deploy/runner/Dockerfile
    user: "0:0"                   # anima-runner changes to 10003 at once (Section 2.2)
    cap_add: [SETUID, SETGID, KILL]
    init: true                    # reaps the processes of the runs
    ulimits:
      core: 0
    pids_limit: ${ANIMA_RUNNER_PIDS:-1024}
    cpus: ${ANIMA_RUNNER_CPUS:-1.0}
    mem_limit: ${ANIMA_RUNNER_MEMORY:-2g}
    memswap_limit: ${ANIMA_RUNNER_MEMORY:-2g}   # equal: no swap, so no page of a home reaches a disk
    environment:
      ANIMA_RUNNER_HUB_SOCKET: /run/anima-runner/runner.sock
      ANIMA_RUNNER_TOKEN_FILE: /run/secrets/runner_token
      ANIMA_RUNNER_SLOTS: ${ANIMA_RUNNER_SLOTS:-2}
      ANIMA_RUNNER_RUN_DISK: ${ANIMA_RUNNER_RUN_DISK:-4g}
      ANIMA_LOG: ${ANIMA_LOG:-info}
    secrets:
      - source: runner_token_runner
        target: runner_token
    volumes:
      - runner_data:/var/lib/anima-runner
      - runner_socket:/run/anima-runner:ro
    tmpfs:
      - /tmp:rw,nosuid,nodev,size=256m,mode=1777
      - /runs:rw,nosuid,nodev,size=${ANIMA_RUNNER_HOMES:-256m},mode=1733
    networks:
      runner:
        ipv4_address: ${ANIMA_RUNNER_IP:-172.30.6.10}
    healthcheck:
      test: ["CMD", "anima-runner", "health"]
      interval: 30s
      timeout: 5s
      retries: 3
      start_period: 10s
    stop_grace_period: 30s
    depends_on:
      hub:
        condition: service_started
    restart: unless-stopped
```

The hub gets (an empty socket path means no runner, as `ANIMA_ROUTES_SOCKET`; a deployment of Compose sets it):

```yaml
      ANIMA_RUNNER_SOCKET: ${ANIMA_RUNNER_SOCKET:-/run/anima-runner/runner.sock}
      ANIMA_RUNNER_UID: "10003"
      ANIMA_RUNNER_TOKEN_FILE: /run/secrets/runner_token
    secrets: [..., {source: runner_token_hub, target: runner_token}]
    volumes: [..., runner_socket:/run/anima-runner]
```

The top level gets the network, the volumes and the secret:

```yaml
networks:
  # The runner only, with a route out: the agent programs call their vendors. A fixed subnet,
  # so the deny list of the hub and the host firewall can hold it. No other service joins it.
  runner:
    enable_ipv6: false
    ipam:
      config:
        - subnet: ${ANIMA_RUNNER_SUBNET:-172.30.6.0/24}
volumes:
  runner_data: {}
  runner_socket: {}
secrets:
  runner_token_hub:
    file: ./secrets/runner_token_hub
  runner_token_runner:
    file: ./secrets/runner_token_runner
```

Rules that the tests of TH214 check:

- The runner has no secret but `runner_token_runner`. It has no `ANIMA_KEY_FILE`, no database URL, no R2 key, no updater
  folder, no `certs` volume, no broker folder, no `/var/run/tailscale`, no Docker socket and no host path.
- The runner joins only the network `runner`. It is not on `database` (DB-001), `gateway`, `localapi`, `notify`,
  `routes` or `acme`. The hub does not join `runner`. No other service joins it.
- The runner publishes no port and listens on no port.
- `ANIMA_PROBE_DENY` of the hub holds `${ANIMA_RUNNER_SUBNET:-172.30.6.0/24}`, so a check of a device cannot reach
  the runner.
- `bin/make-secrets` makes one token: 32 bytes from the OS random source, in standard base64 (44 characters with the
  padding). Each side reads its file, ignores white space at the two ends, and refuses a text that is not the base64 of
  exactly 32 bytes, with a fixed sentence that holds no byte of the file. It writes the same value to two
  files, because a file secret of Compose keeps the owner and the mode of the host and one group cannot hold both
  users: `secrets/runner_token_hub` (`root:10001 0440`, mounted in the hub as `runner_token`) and
  `secrets/runner_token_runner` (`root:10003 0440`, mounted in the runner as `runner_token`). A run user is in
  neither group and cannot read it. Each side reads the token only from its file (SEC-004). `bin/preflight` refuses
  a token file of another owner, mode or size, and two files whose values differ.
- The image of the hub makes `/run/anima-runner` as `10001:10003 2750`. The set-group bit gives the socket that the
  hub makes there the group 10003, which the hub user cannot set itself. So the supervisor (group 10003) can reach
  the socket, and a run user (not in group 10003) cannot even open the folder.

### 2.4 The host firewall

The network `runner` has a route out. Without a rule, a run could reach the host, the other Docker networks, the VPN
(and so each device of the hub through `tailscale0`) and the address of the cloud metadata. On the Hostinger VPS the
file `deploy/headscale/vps/nftables.conf` gets, as it has for Apprise (`define apprise`):

- `define runner_network = 172.30.6.0/24`.
- Forward: drop `ip saddr $runner_network` to `oifname "tailscale0"`, and to `10.0.0.0/8`, `172.16.0.0/12`,
  `192.168.0.0/16`, `100.64.0.0/10`, `169.254.0.0/16` and `127.0.0.0/8`. IPv6 is off on the network.
- Input: drop `ip saddr $runner_network` to each local address of the host.
- DNS: Docker's resolver in the container sends each lookup to the nameservers of the host, from the address of the
  container, so the lookups pass the forward chain. A nameserver of the host in a private range (for example
  `10.x.x.x`) is in the drops above, and the runner then cannot resolve a name. The nameservers of the host must be
  public addresses: the step "Firewall (required)" of the section "Runner" of [deploy/README.md](../deploy/README.md)
  says how to check them.
- Each other packet of the runner goes to the internet.

The runner starts with each deployment (OD-THR159 B), so the rule ships with the install and upgrade path of the
deployment and not as a step that the operator may skip:

- The deploy procedure applies the rule before it starts the service `runner`: on the VPS it installs the file
  `deploy/headscale/vps/nftables.conf`, and for a different host the README gives the same rules and `bin/preflight`
  prints the exact commands. `bin/preflight` says "pending" for a host where the rule is not in place.
- The runner checks the egress itself, when it can (the field `egress` of `ready`, Section 5.3): it tries to connect,
  with a timeout of 3 seconds, to port 443 of the gateway of its network (the host, from the default route of the
  container). The gateway probe decides: the host answers it (a connection or a refusal) when the input rule is not in
  place, so `egress` is `open`; it times out when the rule drops it, so `egress` is `restricted`; when it cannot run
  (no default route, no permission), `egress` is `unknown`. The runner also sends the same probe to
  `169.254.169.254:80`, `100.127.255.254:443` and `10.255.255.254:443` (`ANIMA_RUNNER_PROBES` changes the list). An
  answer of one of them also gives `open`, and one that cannot run gives `unknown`. A silence of those three proves
  nothing, because an address that no host holds is silent with or without the rule.
- The runner refuses to take a run while `egress` is `open`: the hub shows the state `EGRESS_OPEN` (Section 12) and a
  bot on the hub waits with RUNNER_NOT_READY. With `unknown` the runner takes runs, and the read `hubRunner` shows the
  firewall step as pending (`egress: UNKNOWN`) with the sentence "The firewall step of the runner is not confirmed."
- To apply the rule to the live Hostinger VPS needs the confirmation of the operator in chat (VPS-005). This is a step
  of TH214, not done: no session changes the VPS before that confirmation, and until then the runner of the VPS
  reports `EGRESS_OPEN` and takes no run.

## 3. What the runner never holds

No value of this list enters the runner, its volume, its environment, its logs or a message of the channel:

- The hub key (`anima_key`) and each retired key, and each sealed value of the hub. The runner never unseals.
- A database URL or password. The runner has no route to PostgreSQL.
- The R2 keys, the updater key and its password, the Cloudflare token, the TLS key of the hub.
- The socket of the VPN broker, the LocalAPI of Tailscale, and the socket of the route proxy.
- A credential of a device (SSH keys, passwords, the vault of K-E5), a daemon token, an API key, a login token.
- A copy of a sign-in that no run needs now (Section 7.2).

## 4. The channel

### 4.1 Who dials whom (OD-THR154)

The hub listens on the Unix socket `ANIMA_RUNNER_SOCKET` in the volume `runner_socket` (mode of the socket `0660`,
owner `10001:10003`, the group from the folder, Section 2.3). The supervisor dials it. The runner listens on no socket and no port. A run user cannot open the
folder of the socket (Section 2.3).

### 4.2 Mutual authentication

Each side checks the other twice: the kernel names the peer, and the peer proves that it holds the runner token.

1. **Peer credentials.** At `accept`, the hub reads `SO_PEERCRED` and closes the connection, with no byte sent, unless
   the user is `ANIMA_RUNNER_UID` (10003). At `connect`, the supervisor reads `SO_PEERCRED` and closes the connection
   unless the user is 10001.
2. **Challenge.** The hub sends `hello` with `challenge`: 32 bytes from the OS random source, new for each connection.
3. **Proof of the runner.** The supervisor makes its own 32-byte `nonce` and answers `hello` with
   `proof = HMAC-SHA256(token, "anima-runner/1 runner" ‖ challenge ‖ nonce)`.
4. **Proof of the hub.** The hub computes the same value and compares it in constant time (`subtle::ConstantTimeEq`).
   On a difference it closes the connection, writes the event `runner.refused` with the cause `proof`, and waits
   5 seconds before it accepts the next connection. On a match it answers `welcome` with
   `proof = HMAC-SHA256(token, "anima-runner/1 hub" ‖ nonce ‖ challenge)`.
5. The supervisor compares that value in constant time. On a difference it closes the connection and dials again
   after 5 seconds.

The token never crosses the channel. A captured `hello` does not open a new connection, because each `challenge`
and each `nonce` is new. The token, the challenge, the nonce and both proofs go to no log, no error text and no
`Debug` output.

### 4.3 Frames

- Each frame is a 4-byte unsigned length, big-endian, then that count of bytes of UTF-8 JSON: one object with the
  member `type`.
- The reader refuses a length of 0 or above 1 MiB before it reserves memory for it, and then closes the connection. It
  reads exactly the length; it never trusts a length that a member of the JSON gives. A frame that is not one JSON
  object, has an unknown `type` for this protocol, or breaks a limit of Section 5 closes the connection with the
  cause `malformed`. Unknown members of a known `type` are ignored (Section 11).
- The parser is pure. It gets property tests that feed it random and hostile bytes: a length that lies, a split frame,
  a frame of 1 MiB + 1, a wrong type, a wrong base64, a value out of range, a duplicate member.
- One channel at a time. When a second authenticated connection arrives, the hub ends the first one. Before
  `welcome` the hub holds at most 2 connections that are not authenticated, and ends each after 5 seconds.

### 4.4 Live checks and a lost channel

- Each side sends `ping` each 15 seconds when it sent nothing else. When a side receives nothing for 45 seconds, it
  ends the channel.
- When the channel ends, the supervisor dials again: after 1 second, then with a doubled wait up to 30 seconds.
- The runs continue while the channel is down. A run that has no channel for `orphanSeconds` (600) stops with the
  cause `orphan` (Section 7.5), as a `runner` job of K10 Section 7 does.
- At each new channel, `ready` lists each run of the runner. The hub compares the list with its own record
  (Section 5.3): it stops a run that it does not know, with the reason `expired`, and it ends a run that it knows and
  the runner does not list, with the cause `lost`.

## 5. Messages

### 5.1 From the hub to the runner

| `type` | Members | Limit | What the runner does |
| --- | --- | --- | --- |
| `hello` | `protocol` (4), `challenge` (base64 of 32 bytes) | 1 KiB | Section 4.2. |
| `welcome` | `proof`, `hubVersion` | 1 KiB | Section 4.2. |
| `install` | `request` (UUID), `program` (`claude_code` or `codex`) | 1 KiB | Installs the version of its own catalogue (Section 6). |
| `start` | Section 5.4 | 512 KiB | Starts a run (Section 7). |
| `command` | `run`, and the members of K10 Section 6.5 D `Delivered` without `account` and `device`: `id`, `payload` | 128 KiB | Gives the prompt, the answer or the stop to the run, as the daemon does. |
| `stop` | `run`, `reason` (`operator`, `bot_stopped`, `sign_in_removed`, `update`, `expired`; `expired` also for a run of `ready` that the hub does not know, Section 4.4) | 1 KiB | Ends the run (Section 7.5), with the reason as its cause. |
| `forgetSignIn` | `account` (UUID), `copy` (the revision that ends) | 1 KiB | Stops each run of that account that holds that revision or an older one, with the reason `sign_in_removed` (OD-THR157), and refuses a refresh of it. |
| `ack` | `run`, `sequence` | 1 KiB | Drops the events of that run up to `sequence` from its buffer. |
| `refreshAck` | `run`, `outcome` (`kept`, `stale`, `refused`), `copy` (the new revision, with `kept` only) | 1 KiB | Section 8.2: after `kept` the run holds `copy`. |
| `login` | `login` (UUID), `program`, `account` (UUID: the account that the hub will write) | 1 KiB | Starts a sign-in of the hub itself (Section 8.4). |
| `loginReply` | `login`, `code` (1 to 1,024 characters of `A–Z a–z 0–9 _ . ~ # -`) | 2 KiB | Gives the pasted code to the program. |
| `loginCancel` | `login` | 1 KiB | Ends that sign-in. |
| `ping`, `pong` | — | 64 B | — |

### 5.2 From the runner to the hub

| `type` | Members | Limit | What the hub does |
| --- | --- | --- | --- |
| `hello` | `proof`, `nonce`, `protocol`, `runnerVersion` | 1 KiB | Section 4.2. |
| `ready` | Section 5.3 | 64 KiB | Records the state of the runner for `hubRunner` (K1) and reconciles the runs. |
| `installed` | `request`, `program`, `version` (`"0"` when the catalogue has no recipe of the program), `outcome` (`installed`, `present`, `failed`), `cause` (a fixed code of Section 6), `source` and `sha256` (the `https` address of the script of the recipe, at most 2,048 characters with no `@`, and its SHA-256 as 64 lower-case hexadecimal digits; both absent when the catalogue has no recipe) | 4 KiB | Records it and writes the audit entry `agent.install` (BOT-062). A bot that waits for the program starts its run. |
| `state` | `run`, `state` (the states of K10 Section 7: `preparing`, `running`, `finishing`, `done`, `failed`, `stopped`, `refused`), `cause` (a fixed code) | 1 KiB | Updates the run and its thread. |
| `events` | `run`, `sequence` (the last of the batch), `summary` (K8 Section 4.1), `entries` (K8 Section 4.2: 1 to 12 entries, each at most 32 KiB) | 512 KiB | Writes them through the code of K8 Section 4.2, with the same checks and the same normalizer, as if a device sent them. Then `ack`. |
| `offer` | `run`, `offer` (K10 Section 6.5 D `Offer`) | 64 KiB | Records the offer of the run, as `POST /work/v1/thread-control` does. |
| `commandResult` | `id`, `outcome`, `cause` (K10 Section 6.5 C) | 1 KiB | As `POST /work/v1/command-result`. |
| `refresh` | `run`, `program`, `copy` (the revision that the run holds: the one of `start`, or of its last `kept` refresh), `signIn` (standard base64 of 1 to 65,536 bytes), `last` (true for the read at the end of the run) | 96 KiB | Section 8.2. |
| `ended` | `run`, `result` (Section 7.6) | 1 KiB | Ends the run and frees its slot. |
| `loginStep` | `login`, `state` (`installing`, `challenge`, `checking`, `failed`, `expired`, `cancelled`), and with `challenge` only `url` and, for a program that shows one, `code` | 4 KiB | Passes it to the client that opened the sign-in (Section 8.4). |
| `loginDone` | `login`, `signIn` (as in `refresh`) | 96 KiB | Checks the form, seals it and gives it the next revision (Section 8.4). |
| `ping`, `pong` | — | 64 B | — |

Each `run` is the UUID that the hub gave in `start`. The hub drops a frame that names a run it did not start on this
runner, and counts it. Ten such frames in one minute end the channel with the cause `malformed`.

### 5.3 `ready`

```json
{
  "type": "ready",
  "protocol": 4,
  "runnerVersion": "0.9.3",
  "catalogue": [ { "program": "claude_code", "version": "2.3.1" }, { "program": "codex", "version": "0.71.0" } ],
  "installed": [ { "program": "codex", "version": "0.71.0" } ],
  "slots": 2,
  "limits": { "memoryMib": 2048, "processors": 1.0, "hostMemoryMib": 7820, "hostProcessors": 4, "freeDiskMib": 18000 },
  "egress": "restricted",
  "runs": [ { "run": "1d8e…", "state": "running", "lastSequence": 41 } ]
}
```

An optional `persistentWorkspaces: true` advertises a private checkout store (TH231). Missing means false.
Set `ANIMA_RUNNER_WORKSPACES` to a separate durable directory owned by the supervisor, mode `0700`, outside
`work/` and `/runs`. The runner needs GNU tar and write access there. Leave the variable unset to disable it.

The runner reads `limits` from its own control group (`memory.max`, `cpu.max`), from `/proc/meminfo`, from the count
of processors and from the free space of its volume. The values are figures, never a path or a name. The runner
sends `ready` again when a value changes by more than 10 percent, at most each 60 seconds. `egress` is `restricted`,
`open` or `unknown` (Section 2.4); the runner probes it again at each `ready`, and a change sends `ready` at once.

### 5.4 `start`

```json
{
  "type": "start",
  "run": "1d8e…",
  "program": "codex",
  "kind": "bot_run",
  "parent": null,
  "access": "full",
  "prompt": "…the instructions of the bot, the header line and the fence of THR-269, the trigger…",
  "workspace": { "repository": "https://github.com/o/r.git", "base": "main", "branch": "bot/triage/1d8e…" },
  "git": { "token": "ghs_…", "expiresAt": "2026-12-08T13:00:00Z" },
  "signIn": { "account": "7c1f…", "copy": 7, "form": "login_file", "bytes": "<standard base64>" },
  "limits": { "seconds": 14400 }
}
```

- `kind`: `bot_run`, `worker` (then `parent` is the run that started it, THR-272), `session` (OD-THR151) or `check`
  (Section 7.7).
- `access`: the mode of THR-033. A run of a bot is `full` (THR-275).
- `prompt`: at most 256 KiB. The hub composes it (THR-263, THR-269). The runner gives it to the program as the first
  prompt and does not read it.
- `workspace` (optional): the `https` address of the repository of the project (at most 2,048 characters, no `@`), its
  default branch, and the branch of the run (THR-271), each a plain git name. A worker has its own branch. When it is
  absent, the run gets an empty workspace and no clone.
- `workspace.saved` (optional) holds `account` and `repository`, two nonzero UUIDs taken from the authenticated
  account and the GitHub repository record. Only a person explicitly choosing `persistWorkspace` for an
  `ask` session on a capable hosted runner can request it. A fresh GitHub authorization is required each time.
  A bot, worker or unattended client cannot request it.
- `git` (OD-THR158): a GitHub App installation token that the hub made for this run, for this one repository, with
  `contents: write` and `metadata: read` only, and the time at which GitHub ends it (at most 1 hour). The hub sends a
  new one in a `command` of the kind `git` 10 minutes before the end, while the run lives. Absent when the project has
  no GitHub repository.
- `signIn`: the plain login file of the program, or with `form` `api_key` a key of its vendor (THR-344; 1 byte to 4 KiB of
  printable ASCII; `form` is `login_file` or `api_key`), which the hub opened from its sealed copy for this run only,
  `account`, the account of the hub that it belongs to (THR-341), and `copy`, the revision of its value (Section 8). OD-THR153: the hub unseals; the runner never holds the hub key.
- `limits.seconds`: the longest time of the run, from 1 to 86,400 (one day); a `start` out of that range closes the
  channel with the cause `malformed`. The default of the hub is 4 hours (14,400). At the end of that time the run ends
  with the outcome `stopped` and the cause `timed_out`.
- A second `start` with the same `run` changes nothing: the runner answers with the current `state` of that run.
- The runner refuses a `start` with `state: refused` and one cause, checked in this order: `egress_open` while its
  `egress` is `open` (Section 2.4), `too_small` while the slice cannot hold a run (Section 9), and `slots_full` when
  each slot is busy. The hub keeps the trigger as Waiting (RUNNER_NOT_READY, THR-265). It does not queue a start in the
  runner.

## 6. The install on demand (THR-290, BOT-031, BOT-060 to BOT-063)

- The hub sends `install` when a run needs a program that `ready.installed` does not list. It sends at most one
  `install` of a program at a time.
- The runner runs one install at a time. An install for a sign-in of the hub (Section 8.4) waits in the same line.
- The runner takes the recipe of that program from its own catalogue. It runs the steps of `plan` and `install` of TH204
  (moved into the runner by TH217) as the install user 10004, with `HOME` and the working folder
  `/var/lib/anima-runner/programs/<program>/<version>`, a clean environment, no input and a limit of 10 minutes. It
  downloads the script to a file and checks its SHA-256 before anything runs (BOT-062). It keeps no output of the
  script.
- `cause` of a failure is one of `checksum`, `download`, `too_large`, `timed_out`, `exit`, `no_binary`, `folder`,
  `disk`, or `no_recipe` when the catalogue of the runner names no recipe of the program (then `version` is `"0"`).
  The hub shows the bot as Broken with the program "not installed on the hub", and the cause.
- The runner logs the source and the SHA-256 of the script before it runs, and sends them in `installed`. The hub
  writes the audit entry `agent.install` with the program, the version, the outcome, the cause, the source and the
  SHA-256 (BOT-062). They are public values of the catalogue.
- The folder of a version is `10004:10004 0755`: a run user can run the program and cannot change it.
- At each start the runner deletes each folder of a version that its catalogue does not name, except the version
  before the current one, so that a run that started before an update can end.

BOT-031 holds: the image of the runner holds no vendor program, and the program goes into the volume of the runner,
not into the volume or the image of the hub. Section 6.15.3 of agent-threads.md gives the argument.

## 7. A run

### 7.1 The order of a start

1. The supervisor takes a free slot. Else `refused`, `slots_full`.
2. It reports `preparing`.
3. It starts a child as the run user of the slot. The child makes the home `/runs/<random 128 bits>` with mode `0700`
   (the folder `/runs` is `1733`: each user can make a folder there, and no user can list it). The name goes to no
   log.
4. The supervisor gives the child the plain sign-in and the git token through a pipe. The child writes the login file
   of the program (`.claude/.credentials.json` or `.codex/auth.json`, the paths of `login_file` of TH204) in the home,
   mode `0600`, with `O_NOFOLLOW` and `O_EXCL`, and the git token in a file of the home, mode `0600`. The supervisor
   wipes its buffers of both at once (`zeroize`). The child wipes its buffers when the files are written.
   With `form` `api_key`, Codex gets a login file that holds the key (`auth_mode` `apikey`), and Claude Code gets no login file:
   the supervisor keeps the key until step 6 and gives it to the program in the variable `ANTHROPIC_API_KEY` of its environment. The key is never an argument, and no other process of the runner gets it: the clone and each helper start with an
   empty environment. The agent of the run can read its own key, as it can read the login file. A key that breaks its form ends
   the run with `secret_failed`.
5. The child makes the workspace `/var/lib/anima-runner/work/<random 128 bits>` with mode `0700` (the folder `work/`
   is `1733`), clones the repository there with the git token through a credential helper (`anima-runner credential`,
   which reads the file of the home), and makes the branch from `base`. The token is never in an argument, a remote
   address, an environment variable of the program or a log.
   With `workspace.saved` the supervisor locks the account and repository pair until the save finishes.
   A competing session fails with `workspace_busy`. If an archive exists the run user restores it into the new
   workspace in place of the clone and branch switch. The existing branch, index and uncommitted files are kept.
   A failed restore fails the run with `workspace_failed` and does not trigger a new clone.
6. The child starts the program through the drive of `crates/agent-threads` (the same code as the runner of a daemon),
   with the environment cleared except `HOME` (the home), `PATH`, `LANG` and the variables that the adapter of the
   program needs. It holds no capability. Its working folder is the workspace.
7. The supervisor reports `running`.

A failure in steps 3 to 6 ends the run with `failed` and the cause `isolation_failed`, `secret_failed` or
`step_failed`, and the clean-up of Section 7.6 runs.

### 7.2 What the supervisor keeps of the sign-in

The supervisor keeps the plain sign-in only between the frame `start` and the end of step 4, and an API key that a program
reads from its environment until that program started (step 6). The operating system call that starts the program copies its
environment, and that copy is freed with no wipe; the supervisor writes no core file. It keeps no copy for a
later run: each run gets its sign-in from the hub in its own `start`. The Rust type of the bytes has no `Debug`,
`Display`, `Clone` or `Serialize`, and wipes on drop, as `SignIn` of TH204.

### 7.3 Events

The supervisor reads the events of the program through the drive of `crates/agent-threads` and sends them as
`events`, with contiguous sequences from 1, as a daemon does in K8 Section 4.2. It keeps the events that the hub did
not `ack` in memory, at most 4 MiB for each run. When the buffer of a run is full, the run stops with the cause
`buffer_full`. The supervisor sends an `offer` each time the requests of the program change, and each 10 seconds while
the run lives, also when no request is open (Section 14).

### 7.4 Commands

A `command` carries the `payload` of K10 Section 6.5 D: `prompt`, `answer` or `stop`, and the kind `git` of Section 5.4
for a new git token. The supervisor applies the checks of K10 Section 6.5 C (the live process, request and revision)
and answers `commandResult`. A run never answers its own request (THR-275, THR-031).

### 7.5 Stop

On `stop`, on `forgetSignIn`, at the end of `limits.seconds`, at `orphan`, at `buffer_full`, and when the disk of the
run is over `ANIMA_RUNNER_RUN_DISK` (`limit_disk`, checked each 30 seconds), the supervisor asks the program to end,
waits at most 10 seconds, then sends `SIGKILL` to each process of the run user of the slot, and runs the clean-up. At a
`SIGTERM` of the container (an update or a stop of the service), it does this for each run at once, with the cause
`update`, and sends `ended` for each run while the channel lives. The `stop_grace_period` of 30 seconds is enough for
10 seconds of wait and the clean-up.

### 7.6 The end and the clean-up

At each end, in this order:

1. When the login file changed, the refresh of Section 8.2.
2. The supervisor ends every process of the run user. For a saved checkout only, after a successful clone
   or restore and verified process exit, the run user archives the workspace, including ignored files and
   `.git`, without following symlinks. The home, sign-in and credential helper files stay outside the archive.
   Keep secrets out of the checkout itself. The supervisor replaces the previous archive atomically only
   after a successful write. Both save and restore have 60 seconds each. The uncompressed archive is limited
   to 512 MiB, including Git history and metadata, with sparse files counted at their full size. Exceeding
   either limit stops the transfer and leaves the previous archive intact. A save failure reports `workspace_failed`. An abrupt restart during the session
   can lose changes since the last completed save. Disabling the store leaves previous archives on disk.
3. A child as the run user deletes the home and the workspace. Then the supervisor checks that no process of that user
   is left and that the home and the workspace are gone, by their names. The check is by name, not by owner: the
   folders `/runs` and `work/` are mode `1733`, and the supervisor holds no `CAP_DAC_READ_SEARCH`, so it cannot search
   them for the files of a user. A folder that a run made there under a different name is not found by this check; it
   stays until the runner restarts (`/runs` is a memory file system; `work/` is swept at the start, below). Only when
   both checks pass is the slot free. When a check fails, the slot stays closed and `ready` lists it as `slots` − 1,
   until a restart of the runner.
4. `ended` with `result`:

```json
{ "outcome": "succeeded", "cause": null, "seconds": 812, "cleanup": { "home": "deleted", "workspace": "deleted", "signIn": "deleted" } }
```

`outcome` and `cause` are those of K10 Section 7, and the causes of this text: `slots_full`, `egress_open`,
`too_small`, `sign_in_removed`, `sign_in_refused` (Section 7.7), `buffer_full`, `lost`, `timed_out`, `orphan`, `update`, `expired`, and the other
reasons of `stop`. Each member of `cleanup` is `deleted` or `failed`. The branch of the run was pushed by the run;
the clean-up does not push.

At each start of the runner, the supervisor deletes each folder of `work/` and of `/runs`, also the home of a sign-in, (empty after a restart,
because it is a memory file system) before it sends `ready`.

### 7.7 The state of an account and its test (THR-345 to THR-347, TH256)

`sign_in_refused` comes with the outcome `failed`: the last turn failed and the program said that the vendor refused its sign-in.
Claude Code says it with the error `authentication_failed`, and Codex with `codexErrorInfo` `unauthorized` or the HTTP status 401.
The runner reads only these fields, never the words of a message. A run, a session and a test end with it: a run keeps the sign-in
that it started with.

A test is a `start` of the kind `check`: a fixed prompt ("Reply with OK."), the access `ask`, no `workspace`, no `git` and at most 90
seconds. The runner refuses a `check` with more. It refuses each request of the program, sends no `events` and no `offer`, and gives
the slot back as for each run. Only a caller of `testHubAgentAccount` starts one; the hub never does, because it uses the account.

| What the hub sees | State of the account |
| --- | --- |
| A turn of a run, a session or a test completed | WORKING, `last_worked_at` |
| `ended` with `sign_in_refused` | NEEDS_SIGN_IN with REFUSED, `last_failed_at` |
| The computer of a copy reports `signed_out`, is deleted, or its token is revoked | The value is deleted: NEEDS_SIGN_IN with COMPUTER_SIGNED_OUT. The account stays, so its bots keep it. |
| A new sign-in, copy or key | NOT_USED |
| Each other end: a stop, a time-out, a limit, a fault of the network or of the project | No change |

The hub writes a result only when the run held the current revision of the account, or an older one with no new value from the person
after it (`signed_in_at`). So a late failure of an old sign-in does not mark a new one. The change to NEEDS_SIGN_IN and its one
notification (`agent_account`) are in the transaction that ends the run. A second refusal in the same state sends nothing. No run starts
with an account that needs a sign-in, but a test of an account with REFUSED can: when it works, its bots go on.

The audit has `agent.account.test` for the start of a test and `agent.account.refused` for the change to NEEDS_SIGN_IN. Each names the
program, the account identifier, the kind and the revision; none names a value, a path or the label.

## 8. The copy of the sign-in on the hub (design finding 5)

### 8.1 The revision of the copy (CHANGED: K2)

The hub holds one value for each account (THR-341, `bots.agent_account_values`, migration 1113 of K2), with the column
`copy bigint not null` and the default the next value of the sequence `bots.hub_sign_in_copies`. A new copy from a node (K8
Section 14.5), a sign-in of the hub itself and a refresh that the hub keeps each take the next value of that sequence. So a revision never repeats, also after a removal and a
new copy, and a `forgetSignIn` of an old revision never matches a run of a newer copy.

### 8.2 A refresh

The program can refresh its tokens during a run and write a new login file in the home. Then the copy of the hub is
old, and when the vendor replaces the refresh token at each refresh, the next run of the hub fails.

- The supervisor reads the login file of each run at the end of the run, and each 5 minutes while it runs (OD-THR156).
  It reads it through a child as the run user, with the checks of K8 Section 14.4 steps 4 to 6 (no link, a regular
  file, the owner, mode `0600`, one link, 1 byte to 64 KiB, one JSON object). When the bytes differ from the bytes
  that the run got or last sent, it sends `refresh` once, with the revision that the run holds. One `refresh` of a run
  waits for its answer at a time (at most 30 seconds). The read at the end of the run first waits for the answer to
  the refresh before it, and its `refresh` has `last: true`.
- A run with `form` `api_key` sends no `refresh`, and the hub refuses one for an account that holds a key (THR-344).
- The hub checks: the run is a run of this runner with this program; `copy` is the revision that the run holds (the
  one of `start`, or of its last `kept` refresh); the account of the run still holds a value; at most one
  `refresh` of a run each 4 minutes, except one `refresh` with `last: true`, which passes also within the 4 minutes;
  no `refresh` of the run passes after it. Then, in one transaction, when the current revision is `copy`, it seals the
  new bytes for the account of the run (`bots.agent_account_values:<account>:<program>:<kind>`), replaces the copy, gives it the next
  revision (Section 8.1), writes the audit entry `agent.sign_in.refresh` (program, account, device, revision; never a byte),
  and answers `refreshAck` `kept` with the new revision in `copy`. The run holds that revision from then on, so a
  vendor that replaces its refresh token at each refresh leaves the hub with the live token after each refresh of the
  run. When the current revision is greater, it keeps its copy and answers `stale`: a different run refreshed first
  (OD-THR156, first wins). A copy that was removed, or a check that fails, gives `refused`, and the hub drops the
  bytes.
- The hub wipes the buffer of the frame and of the decoded bytes. It never echoes the bytes.

### 8.3 A removal

The rules of a node in this section are for a copy that came from that node. A sign-in of the hub itself (Section 8.4) ends only
when the person removes it, or when the vendor ends it: a sign-out or a removal of a computer does not touch it.

- The hub deletes the account and its value when the person removes it (`removeHubAgentAccount`). It deletes the value only, and
  the account stays with its label and its bots and needs a new sign-in (THR-348), when the node reports `signed_out`
  (K8 Section 14.2; TH205 builds this caller), when the device is deleted (cause `device_removed`) and, CHANGED in K8
  Section 14.2, when the person revokes the daemon token of the device (`revokeDaemonToken`, cause `device_revoked`).
  After a revoke the hub can no longer see a sign-out on that node.
- In the same transaction it writes `agent.account.remove` for the first, and `agent.sign_in.remove` for the others. After the
  commit it sends `forgetSignIn` with the account and the revision that ended. Each run of that account on the hub stops
  (OD-THR157), a run of a different account goes on, and the bots on the hub that use that account are Broken with `HUB_SIGN_IN_MISSING` (THR-264).
- When the channel is down at the removal, the hub sends `forgetSignIn` first after the next `ready`, before any
  `start`.

### 8.4 A sign-in of the hub itself (R-976, IT-3)

A person can sign the hub in to a program with no computer. The program of the vendor does the sign-in, in the runner. Anima
never asks for a password. K1 has the subscription `hubAgentSignIn` and the mutation `replyHubAgentSignIn`.

The rules:

1. Only a person starts a sign-in, in the app or a browser. An API key, a command-line token, an AI agent and an MCP tool cannot
   (as R-771, MCP-004). `anima code bot sign-in <program>` prints the address of the Integrations page and starts nothing.
2. The address of the vendor comes from a fixed list in the client. The client shows no other address as a link.
3. The code of the vendor, the pasted code and the login file are in no log, event, audit entry, error, notification, backup or
   `Debug` output (LOG-007). The two codes are only in memory.
4. The old sign-in stays until the new one works. A cancelled, failed or expired sign-in changes nothing.
5. The hub holds one sign-in for each account (THR-341). A new one replaces it, from a computer or from this flow. A sign-in that
   names no account is for the default account of the program.

| Program | What the person does |
| --- | --- |
| Codex | Opens the page of OpenAI and enters the one-time code that Anima shows |
| Claude Code | Opens the page of Anthropic, approves, and pastes the code that the page shows |

- The sign-in runs as the user 10005, in a home of its own with mode `0700`. It has no workspace, no git token and no prompt, and
  no run can read it. It takes no slot. One runs at a time; a sign-in for the other program waits for its turn.
- The runner starts the program with the fixed arguments of its recipe. When the program is not installed, the install of
  Section 6 goes first. A cancel does not stop an install that runs.
- The runner accepts an address only when it is the page of that vendor in the recipe. Else the sign-in fails, and the address
  goes nowhere. The hub checks the address again.
- It ends after 10 minutes, at `loginCancel`, and when the channel ends. The hub sends `loginCancel` when the client ends the
  subscription. The runner ends each process of the user and deletes the home before it reports the end.
- At `loginDone` the hub checks that the bytes are one JSON object. In one transaction it seals them for the account
  (Section 8.2), makes the account when it is new, and gives the value the next revision (Section 8.1). It writes the audit entry
  `agent.account.add` or `agent.account.sign_in` with the program, the account, the kind and the revision. `agent.sign_in.refresh` and
  `agent.sign_in.remove` stay as they are, with no device.
- The client that opened the sign-in is the only one that can give the code. A second subscription for the same program gets
  CONFLICT. A runner that is not ready gives UNAVAILABLE; one with a different `protocol` says "Update the runner".

What stays possible: who controls the hub can use this sign-in, as with a copy. Who controls the hub can show the code of a
sign-in that they started, so the client tells the person to check that the page names the right program. A run on the hub uses
the account of the person at the vendor, with its limits and its cost.

## 9. Limits and the warning of a small hub (THR-290)

- The runner has its own limits of processor, memory, swap, processes and disk (Section 2.3). A run cannot take the
  memory of PostgreSQL or of the hub: the kernel ends a process of the runner, not of the hub, when the runner reaches
  its limit.
- `ANIMA_RUNNER_SLOTS` (default 2, at most 64) is the count of runs at one time, workers included. The number of
  workers that the person sets (THR-272, no upper limit) stays; a worker over the free slots waits, and the Home says
  "Waits for a slot of the runner".
- The values `2g`, `1.0`, `1024` processes, `4g` of disk for each run and 2 slots are placeholders. TH219 measures one
  run of each program, with and without workers, and sets them.
- The warning of THR-290 (`hubLoadWarning`, task TH217) is true when the runner is not up, when it sends no `limits`, when
  `memoryMib` divided by `slots` is below the need of one run (placeholder 1,024 MiB, measured by TH219), or when
  `hostMemoryMib` − `memoryMib` is below the need of the hub and its database (placeholder 1,024 MiB). The rule is pure
  and takes the figures as parameters. `SmallHub` of TH204 (`runner/load.rs`) changes to this rule.
- The size rule (R-772, OD-THR159 B). A runner starts on each hub, but it takes a run only when the slice holds
  one. When `memoryMib` divided by `slots` is below the need of one run, or `hostMemoryMib` − `memoryMib` is below the
  need of the hub and its database (the two figures above), the runner starts, sends `ready` with its `limits`, takes no
  run, and `hubRunner.state` is `TOO_SMALL`; the Home says "This hub is too small for a run on the hub (size)".
- The limit is the measure of TH219. Until TH219 sets it, the placeholders above hold. HAG-002 gives a hosted hub of
  one processor and 1.5 GiB, which leaves the runner at most 512 MiB after the 1,024 MiB of the hub, below the
  placeholder; the load test of 2026-12-03 gives a free slice of 0.125 processor and 0.75 GB. Neither fits one run (not
  measured: TH219). TH219 records the measured figures for these two sizes and for a paid slice, and sets the limit
  in the same commit.

## 10. Where a runner exists (OD-THR159 B)

Each deployment starts a runner (R-772: "On by default everywhere"). The runner takes runs only when the
firewall rule is not known to be missing (Section 2.4) and the slice is large enough (Section 9).

| Place of the hub | Runner |
| --- | --- |
| A hub of Docker Compose (self-hosted, and the hub of Anima.ing on the VPS) | The service of Section 2.3, with no profile: `docker compose up -d` starts it, and `ANIMA_RUNNER_SOCKET` has a default. The install and upgrade path applies the firewall of Section 2.4 first. |
| A hosted hub of the pool | The pool runs the same image with the same rules as a second container for each hub, with its own limits, its own volume and the firewall of Section 2.4. On a slice too small for a run (the free slice of 0.125 processor and 0.75 GB, THR-290) the runner starts and takes no run: `TOO_SMALL` (Section 9). The private plan of the pool owns the build; this text is its contract. |
| The hub of the one-click install (`anima-local-hub`) | It starts no runner of its own. That hub has no Docker, so a user of its own or a different process do not give the separation there; the ruling R-782 decides it. On that hub the place "the hub" is served by the node of the same computer: a run or a session on the hub is a start through the hub on the daemon of that computer and its runner of threads, with the gates of a start on that node. The daemon's folder sandbox denies the hub root of `anima-local-hub` to each such run. No second runner process starts, and no copy of a sign-in goes to the hub. When no daemon of that computer is enrolled as a node, the hub reports `NOT_INSTALLED` with the sentence "This hub has no runner on this computer." |

A hub whose runner is not `READY` shows the place "the hub" as not available, with the cause from `hubRunner.state`:
`NOT_INSTALLED` "This hub has no runner. Name a node."; `DOWN` "The runner is not running."; `EGRESS_OPEN` "The runner
waits for the firewall step."; `TOO_SMALL` "This hub is too small for a run on the hub (size). Name a node."; the state
`VERSION_MISMATCH` as in Section 11. A bot on the hub waits with RUNNER_NOT_READY. The default place of a new bot
(OD-THR136) is the hub only when `hubRunner.state` is `READY`; otherwise the form has no default and asks for a node.

## 11. Versions and an update

- `protocol` is an integer. This text is protocol 4 (`form` in `signIn`, TH257; `account` in `signIn`, `forgetSignIn` and `login`, TH255, made protocol 3, and Section 8.4 protocol 2). The hub accepts a runner with the same `protocol` only. On a
  different one it answers `welcome` with no proof and the member `refused: "protocol"`, ends the channel, writes
  the event `runner.refused` with both versions, and `hubRunner.state` is `VERSION_MISMATCH`. Each bot on the hub then
  waits with RUNNER_NOT_READY.
- A new member of a message is optional and is ignored by an older reader. A new `type`, a new required member or a
  change of meaning makes a new `protocol`.
- The hub and the runner come from one commit and one version tag. An update of the hub (ROL) updates both images in
  one step. The runner stops its runs at `SIGTERM` (Section 7.5) and the threads show Stopped, with the cause
  `update`. The hub does not start a trigger again for a stopped run.
- The catalogue of the runner decides the version of a program. The client shows the version that `installed` named.

## 12. K1: the state of the runner (NEW)

```graphql
extend type Query {
  "NEW. The state of the runner of this hub (K12). Any token. It holds no sign-in, path or token. Command: `anima code runner`. MCP read tool: `anima_code_runner`."
  hubRunner: HubRunner!
}

"NEW. What the hub knows of its runner."
type HubRunner {
  state: HubRunnerState!
  "The version that the runner sent in its `hello`. Null when no runner was seen since the start of the hub."
  version: String
  slots: Int!
  activeRuns: Int!
  programs: [HubRunnerProgram!]!
  "The figures of `ready.limits`, in MiB and processors. Null when the runner sent none."
  memoryMib: Int
  processors: Float
  "The time of the last frame of the runner."
  seenAt: DateTime
  "NEW. What the runner found of its route out (Section 2.4). UNKNOWN shows the firewall step as pending."
  egress: HubRunnerEgress!
  "The connected runner can keep a checkout between supervised sessions."
  persistentWorkspaces: Boolean!
}

"NEW."
enum HubRunnerEgress { RESTRICTED OPEN UNKNOWN }

"NEW. NOT_INSTALLED: `ANIMA_RUNNER_SOCKET` is empty. DOWN: no channel. VERSION_MISMATCH: Section 11. EGRESS_OPEN: the runner found its route out unrestricted and takes no run (Section 2.4). TOO_SMALL: the slice cannot hold a run and the runner takes none (Section 9). READY: a channel, and the runner takes runs."
enum HubRunnerState { NOT_INSTALLED DOWN VERSION_MISMATCH EGRESS_OPEN TOO_SMALL READY }

"NEW."
type HubRunnerProgram {
  program: AgentThreadLaunchProgram!
  "The version of the catalogue of the runner."
  version: String!
  installed: Boolean!
}
```

No mutation. The install of a program stays on demand (THR-290). `BotReason.RUNNER_NOT_READY` (R-769) keeps its
meaning; the Home names the cause from `hubRunner.state`.

## 13. What changes in other texts after the ruling

| Text | Change |
| --- | --- |
| [deploy/compose.yaml](../deploy/compose.yaml), `deploy/runner/`, `bin/make-secrets`, `bin/preflight`, `deploy/headscale/vps/nftables.conf`, the README, the deploy procedure | Section 2 (TH214), with no profile; the install and upgrade path applies the firewall (Section 2.4). |
| K1 [schema.graphql](schema.graphql) | Section 12 (TH215). |
| K2 [database.md](database.md) | The column `copy` (Section 8.1), in the range of `bots`. Approved by R-772; since TH255 in `bots.agent_account_values` (R-NEW-agentaccounts). |
| K7 [conventions.md](conventions.md) | The settings `ANIMA_RUNNER_SOCKET`, `ANIMA_RUNNER_UID` and `ANIMA_RUNNER_TOKEN_FILE` of the hub, and the settings that `anima-runner` reads (`ANIMA_RUNNER_HUB_SOCKET`, `ANIMA_RUNNER_TOKEN_FILE`, `ANIMA_RUNNER_SLOTS`, `ANIMA_RUNNER_RUN_DISK`, `ANIMA_RUNNER_PROBES`, `ANIMA_RUNNER_DATA`, `ANIMA_RUNNER_RUNS`, `ANIMA_LOG`); the runner token in the list of values that are never logged. |
| K8 Section 14.2 ([agent-sign-in-copy.md](agent-sign-in-copy.md)) | The removal on `revokeDaemonToken`, cause `device_revoked` (Section 8.3). Approved by R-772. |
| THR-264, THR-290 and BOT-031 | "The runner of the hub" is the service of this text. The program goes into the volume of the runner, as the install user of the runner, not into the data volume of the hub as the hub user. |
| `crates/hub/src/fleet/bots/runner/` (TH204) | `install.rs` and `home.rs` move into the runner (TH217). The hub keeps `sign_in.rs` (seal and open), the store and the rule of `load.rs`. |

## 14. Changes after the ruling (R-772)

These are corrections of the approved text that the build of TH214 to TH218 found. Each one says what the
code does; none changes a decision of R-772. Recorded at the consolidation of the branches on
`code/bots-sessions` (version 4.67 of [agent-threads.md](../docs/proposals/agent-threads.md)); the last four rows
come from the build of TH217 and TH218 (version 4.68).

| Section | Correction |
| --- | --- |
| 2.3 | The token is the standard base64 of exactly 32 bytes; white space at the ends is ignored; any other text is refused with a fixed sentence. |
| 2.3, 13 | K7 also lists the settings that `anima-runner` reads in its own container. |
| 2.4 | DNS: Docker's resolver asks the nameservers of the host from the address of the container, so a private nameserver hits the drops. The text said that Docker's DNS needs no rule. |
| 2.4 | The gateway probe decides `open` or `restricted`. The three other targets can only add `open` or `unknown`. |
| 4.4, 5.1 | A run of `ready` that the hub does not know gets `stop` with the reason `expired`. |
| 5.2, 6 | The install cause `no_recipe`, with the version `"0"`, for a program that the catalogue does not name (the catalogue is empty until BI2a and BI2b). |
| 5.4 | The refusals `egress_open` and `too_small`, before `slots_full`. `limits.seconds` is 1 to 86,400; the end of that time gives the cause `timed_out`. `workspace` is optional. |
| 7.6 | The clean-up checks the home and the workspace by name, not by owner (mode `1733`, no `CAP_DAC_READ_SEARCH`). A folder under a different name stays until a restart. The sweep of `work/` at the start of the runner is not built yet (TH216 left it; TH193 or TH217 builds it). |
| 9 | `hubLoadWarning` has one owner, TH217. |
| 12 | The command is `anima code runner`, and the MCP read tool `anima_code_runner`, as built. |
| 5.1, 5.2, 8.2 | A run holds the revision of its last `kept` refresh: `refreshAck` `kept` names it in `copy`, and the next `refresh` of the run names it. The text kept the revision of `start`, so the second refresh of a run was always `stale` and a vendor that replaces its refresh token left the hub with a dead token (TH218). |
| 5.2, 6 | `installed` carries `source` and `sha256` (limit 4 KiB), and the hub writes `agent.install` again (BOT-062). The text gave the frame neither, so TH217 had dropped the entry (TH217). |
| 8.1 | The revision is the next value of one sequence, not the old value + 1: after a removal and a new copy the revision started again at 1, so a late `forgetSignIn` of the old copy could stop the runs of the new one (TH218). |
| 5.2, 8.2 | `refresh` has `last` for the read at the end of the run, which passes once also within the 4 minutes; the text refused the last refresh of a run that refreshed less than 4 minutes before its end (TH218). |
| 5.4, 7.4 | The `command` of the kind `git` has the `payload` `{"kind": "git", "token": "ghs_…", "expiresAt": "<RFC 3339>"}`: the new token of the run and the time at which GitHub ends it, as in `start.git`. The text named the kind and no member. The hub sends it 10 minutes before the end and again each minute while GitHub gives no token; it never revokes the old token, which a push may still hold (TH193). |
| 5.2, 7.3 | The hub writes each `events` batch as the entries of the thread of the run, whose ID is the ID of the run and which has no device (K2 migration 1086, R-778), then answers `ack` with the last entry that it holds. A batch that fails the checks of K8 Section 4.2 or does not name the run as its runner is acknowledged and not stored, so that the runner frees it (TH193). |
| 6, 7.1 | Each recipe pins the SHA-256 of the program that the install leaves, and the fixed environment that turns its self-update off. The install checks the pin after `installed` and `present` (cause `checksum`), and the drive checks it again before each run: a different program ends the run `failed` with `program_mismatch` and never starts. A program with no recipe ends the run `failed` with `step_failed`. The environment of step 6 is `HOME`, `PATH`, `LANG` and the environment of the recipe (TH193). |
| 5.1, 7.3 | The supervisor frees the events of a run up to the `sequence` of an `ack`; an `ack` of a sequence that it did not send changes nothing. Each `events` batch holds one entry. `ready` lists, for each run, the last sequence that it sent (TH193). |
| 7.3, 7.4 | The drive answers no request of the program (THR-275) and sends no `offer` yet: a request stays open until a stop or `limits.seconds`. A `command` other than the kind `git` is refused with `no_process` until the commands of a person are built (TH193). |
| 7.3 | The supervisor sends the `offer` of a session each 10 seconds while the run lives, also when no request is open, so that the hub, which keeps an offer for 30 seconds, always holds the current one. The text said "each 10 seconds while one is open". A session takes the commands `prompt`, `answer` and `stop` of Section 7.4; a run of a bot still refuses them with `no_process` (TH210, R-780). |
| 2.4 | The one-click hub (`anima-local-hub`) has its separation decided by R-782: the node of the same computer serves the place "the hub", and the daemon's folder sandbox denies the hub root to each run. The text left this open. TH220 builds it. |
| 10 | As built by TH220: `anima-local-hub` names the folder of the daemon of the same person (`ANIMA_THIS_COMPUTER_DAEMON`, [conventions.md](conventions.md)), and the hub takes the device of its `daemon.json` only when it holds that device with an enrolled daemon. A start on the hub is kept as a start on that node (the placement `node` with its device, K2), and a bot placed on the hub is kept on that node with the one folder that the node offers for the project. `hubRunner.state` is `READY` while that node is enrolled and `NOT_INSTALLED` otherwise; K1 has no field for a sentence, so the sentence "This hub has no runner on this computer." comes in the refusal of the start (`UNAVAILABLE`, `NOT_INSTALLED: …`) and of `makeBot`. The wall of the daemon is `bwrap` on Linux (an empty folder over the hub root and the socket folders, its own process numbers) and `sandbox-exec` on macOS (each read, write and socket connection there denied), around each agent program, in each mode; a missing wall program fails the start. |
| 10, 14 | Correction after the security read of TH220 (2026-12-09): the wall of the daemon is defence in depth, not a boundary against a determined program of the same account. A run runs as the person, so it can write files in the home of the person that a later program of that person runs outside the wall (for example a start file of a shell or of a desktop entry), and on macOS it can ask launchd to start a job. The daemon takes the folders of the hub from the file `one-click-hub.json` that `anima-local-hub` writes in the folder of the daemon ([conventions.md](conventions.md)), never from the environment of a run. On Linux it covers the whole `anima` folder and the whole runtime folder of the person (`/run/user/<uid>`: the socket of the database, the session bus, the agent of SSH), with its own IPC, an end with the holder, and no `DBUS_SESSION_BUS_ADDRESS`; a missing folder of that file refuses the start. A real boundary needs a separate account, made at the install with administrator rights. That is open decision OD-THR160 of [agent-threads.md](../docs/proposals/agent-threads.md). |
| 5.1, 5.2, 8.4 | R-976 approved the text of a sign-in of the hub itself. As built (IT-3): the states of `loginStep` are the six of Section 5.2, `STARTING` of K1 comes from the hub, and `loginDone` is the success. The text gave 60 seconds after the client goes away; the hub sends `loginCancel` at once, because no client can take a sign-in over. The text checked the host of the address; the runner checks the whole page. A failure has no cause, so the client shows the state of the runner beside it. |
