# Local host control (OS3-R1 / OS3-R3)

This is the implemented read-only slice of the proposed host-control contract. It does not change K1/K8/K10, add a hub function or expose an MCP tool. It adds no TUI. The existing graphical console remains primary. Network/display mutations, enrollment, jobs, update control and remote access are not operations in version 1.

## Transport and authority

Linux Unix stream socket `/run/anima-osd/control.sock`; no TCP listener. The service runs as its own unprivileged OS account. Its runtime directory must be canonical, owned by that account and mode 0700; the socket is mode 0600. The server permits only that account and root using kernel peer credentials. The diagnostic client checks peer ownership and private path permissions before sending. There is no password, token or arbitrary-command field. The existing authenticated local console can invoke the diagnostic client through its privileged session; ordinary browser content never receives access to the socket.

The server refuses an occupied socket path and never deletes a pre-existing file on start. Graceful interrupt removes only its own socket inode. systemd owns runtime-directory cleanup on stop/restart; a manually killed process can require owner inspection/removal of a stale socket. An untrusted or shared writable parent directory is refused.

One UTF-8 JSON request ending in newline per connection, maximum 1024 bytes including newline. The server returns one JSON reply ending in newline and closes. Additional requests on that connection are not dispatched. Unknown fields/operations and malformed input are rejected. A request has one second to complete; a reply write has one second. At most eight accepted exchanges run concurrently; excess connections close without a reply. systemctl probes run concurrently with a one-second deadline each and bounded output. Clients must tolerate a disconnected or busy service and report unavailable rather than fabricate success. The bundled client uses a four-second total deadline and a 16384-byte reply cap.

## Requests and replies

Request: `{"version":1,"operation":"status"}` or `{"version":1,"operation":"diagnostics"}`.

Reply: `{"version":1,"result":"status","value":{...}}`, or result `diagnostics`, or result `error` with value `invalid_request`, `unsupported_version`, `request_too_large`, or `timed_out`. Unsupported integer versions fail before dispatch. The client exits nonzero for transport/protocol failures or an error reply. It prints a successful structured reply as one JSON line.

Status fields: `hostname` and `kernel` (strings or null), `uptime_seconds`, `memory_total_bytes`, `memory_available_bytes` (unsigned integers or null), and `service_root_read_only` (boolean or null). Reads are bounded and use fixed kernel paths. Missing/unreadable/unparseable values are null, not zero. This sample is not an atomic snapshot and contains no CPU utilization estimate, filesystem allocation, enrollment identity or workload readiness.

Diagnostics fields: `service_root_read_only`, `monitoring`, `private_link`. Unit states are `active`, `inactive`, `failed`, `activating`, `deactivating`, or `unknown`. Only the fixed anima-daemon and anima-link unit names are queried. Missing tools, nonzero exit, timeout or unrecognized output mean unknown. A configured absolute systemctl executable is an administrator launch setting, never a client parameter. Subprocess stdin is closed, environment is cleared except LANG, output is capped, and raw stderr is not returned. Safe probe failure categories go to stderr/journal without raw command output.

A read-only mount observed from this service's mount namespace is not proof of whole-host security. Running monitoring/link processes do not prove a reachable hub, enrollment or ability to accept work. The UI must not label those facts Connected or Ready for agents.

## Verification and remaining boundaries

The integration tests drive the real binary/socket and client, covering valid reads, malformed/version/oversize refusal, missing probe commands, private directory policy, occupied-path protection and continued operation after bad requests. Local tests do not establish installed NixOS, real-account, physical-device, performance or release acceptance. No claim of smaller ISO or faster boot follows from this slice. Read-only local diagnostics are the compatibility seam; future mutation and operation-progress versions require explicit contract review before expansion.

## Build and run

From the repository root, build/check with the pinned workspace compiler:

```sh
cargo test -p anima-osd --locked
cargo clippy -p anima-osd --all-targets --locked -- -D warnings
```

A source-built Nix package and disposable NixOS service test use the OS flake's locked Nixpkgs. Only this crate and the transitive packages in the workspace lockfile are projected into the build, avoiding vendoring the whole desktop/hub dependency graph. There is no second hand-maintained dependency lockfile. The Nix build uses that Nixpkgs compiler (currently Rust 1.95); workspace checks use Rust 1.100. This preview verifies both, but does not claim a single release toolchain across them.

```sh
NIX_REMOTE=daemon nix --extra-experimental-features 'nix-command flakes' build \
  --impure --file os/tests/nixos/control-build.nix package --out-link /tmp/anima-osd-package
NIX_REMOTE=daemon nix --extra-experimental-features 'nix-command flakes' build \
  --impure --file os/tests/nixos/control-build.nix vm --out-link /tmp/anima-osd-vm
```

To exercise manually without installing a service, create an owner-only runtime directory and run the built binary with `--socket /absolute/private-directory/control.sock serve --systemctl /absolute/path/to/systemctl`. In another terminal, use the same `--socket` followed by `status` or `diagnostics`. Interrupt the server normally to clean up its socket. These are diagnostics, not a TUI or normal setup requirement.

The AnimaOS appliance enables `services.anima-os-control` with the Rust package from `control-package.nix` and publishes the read-only console snapshot. The authenticated console uses the controller for its Diagnostics action. Custom configurations can leave the module disabled and use the in-process diagnostics. Controller failures appear in the console with an explicit retry.

The VM test uses synthetic active/failed systemd units in place of the real monitoring and link programs. It verifies process-state interpretation, ordinary-user refusal, restart and runtime cleanup. It does not validate the hosted link, actual daemon enrollment or graphical hardware. Read the OS3-R1 entry in `docs/need-human-testing.md` before claiming an installed-console result.

## Implemented diagnostic jobs, version 2 (OS3-R3)

This bounded slice adds only persistent read-only diagnostic collection. It adds no privileged executor, host mutation, secret-bearing input, preparation/confirmation flow or generic command bridge. The same private socket and kernel-peer policy apply. Version-1 reads remain available and compatible. The service needs an explicit `--state-directory` to enable jobs; without it version-2 requests return `jobs_unavailable`.

Requests (one JSON line, existing 1024-byte request limit):

```json
{"version":2,"operation":"operation_start","request_id":"bbd7e880-25b9-46fb-9342-42f17d38dd11","action":"diagnostics"}
{"version":2,"operation":"operation_get","request_id":"bbd7e880-25b9-46fb-9342-42f17d38dd11"}
{"version":2,"operation":"operation_list","after":null}
{"version":2,"operation":"operation_cancel","operation_id":"019b0000-0000-7000-8000-000000000001"}
```

Only `diagnostics` is a valid action. Unknown actions/fields are rejected, so no accepted request can be changed into another action. Start rejects a nil request UUID. Start/get use the original request UUID; cancel uses the returned operation UUID. List returns at most 32 records with a `next` cursor, passed as `after` for the next page. IDs are local deduplication/lookup keys, never credentials. The client checks reply version, result kind and requested identity. CLI equivalents are `job-start UUID`, `job-get UUID`, `job-list [--after UUID]`, and `job-cancel UUID`.

Replies have version 2 and `result` of `operation`, `operations`, or `error`. An operation value contains `id`, `request_id`, `action`, `state`, `revision`, `cancel_requested`, `created_seconds`, `updated_seconds`, `boot_id`, and `result`. List value contains `records` and `next`. Error value is one of `invalid_request`, `jobs_unavailable`, `busy`, `not_found`, `cancel_not_allowed`, or `journal_unavailable`, or `timed_out`. A transport failure is an ambiguous outcome: retry the same request ID or query it. Never infer that the job was rejected from a lost reply.

States are queued, running, succeeded, cancelled and interrupted. A successful result uses the existing diagnostic schema. Unknown unit state stays unknown. Revisions increase on persisted transitions. The recorded boot ID identifies the boot on which the controller accepted the operation.

The authenticated console saves its request UUID before dispatch in a root-only file under `/run`. Authenticated sessions share a lock on that receipt. After console exit or lock, reopening Diagnostics queries the saved UUID, including when the start reply was lost. The adapter checks the controller operation identity and revision across sessions. A terminal result or a missing request clears the console's receipt. The next explicit check can then start a fresh job. The controller's persistent history remains available from the CLI after reboot.

Admission reserves a durable queued record before starting either fixed systemctl probe. Up to eight nonterminal diagnostic jobs are accepted. Journal work runs on blocking workers, serialized separately from version-1 status probes. At most two job admissions can wait on journal I/O; further job requests return busy, reserving exchange capacity for version-1 reads. A two-second reply deadline returns timed_out while already dispatched acceptance is allowed to finish; its request ID remains the recovery key. Repeating a retained request ID returns the same operation and never reruns its probes, even after restart. Cancellation of a queued job records cancelled before probes begin. Cancellation of a running job records the request; its bounded probes finish/clean up before the final cancelled record, with no diagnostic result exposed. Terminal cancellation is idempotent for cancelled jobs and refused for other terminal states.

The service-owned directory must exist, be canonical, mode 0700 and owned by the service user. An exclusive lifetime file lock refuses a second process using it. Each private JSON record is bounded to 16 KiB; atomic rename with file and directory sync commits transitions. Pending writes cannot authorize work before a committed record exists. On restart, incomplete operations become interrupted and are not replayed. Corrupt/unavailable journals disable jobs with journal_unavailable while the service still serves version-1 reads; recovery requires owner inspection and service restart. A write failure stops later job transitions/admission until restart; no new work starts from an uncommitted acceptance. Version-1 status remains usable after an in-process job write failure.

Retention keeps at most 256 terminal records for seven days; cleanup runs at startup, job requests and completion, so an idle process can retain expired files until its next request. Active records are never evicted. Retention bounds use wall time conservatively if the clock moves backward. After eviction, old request IDs no longer deduplicate; callers must not retry an old terminal request automatically. The NixOS service explicitly persists `/persist/anima-osd-jobs`, prepares its owner/mode, waits for the mount and grants write access only to that directory under its existing restricted service policy.

The diagnostic adapter uses the controller when enabled. The service's retained history and the console's pending request have separate lifetimes. Broader contract requirements below remain future work.

## Machine report: `anima-osd check` (OS3-R30)

`anima-osd check` checks the machine one time and writes one JSON object. It is a command, not a socket operation: the
socket service is unprivileged and cannot read Docker, the private link or the workspaces. The command needs root and
refuses other accounts. The console runs it as the operation `machine-check` after the owner unlocks the session. The
reasons stay on this machine: `anima-osd check --states` gives the identifiers and the states only, and only that part goes to the hub
(R-986, OD-AOS23 of [the proposal](../docs/proposals/spare-computer-os.md)).

```json
{"schema":1,"checks":[{"id":"os.docker","title":"Docker","state":"problem",
  "reason":"Docker is not running, so no application or agent runs. Restart this computer.",
  "help":"https://www.anima.ing/support#os-docker"}]}
```

- `id` is stable. A new meaning gets a new identifier. The identifiers are `os.docker`, `os.disk`, `os.memory`, `os.network`,
  `os.private-link`, `os.updates`, `os.workspace-image`, `os.agent-sign-in`, `os.clock` and `os.watchdog`.
- `state` is `ok`, `problem` or `could-not-check`. A fact that the command cannot read, or an answer in a form that it does
  not know, gives `could-not-check`. A reader must treat a state that it does not know in the same way.
- `reason` is one line of fixed words, with counts and sizes. It never holds the output of a program, a name, an address, a
  path of a user or a credential. The agent sign-in check reads the type and the size of a sign-in file and does not open it.
- `help` is made from `id`. The address is the support page; its text for each identifier is not written yet.

`anima-osd check --states` prints `{"schema":1,"checks":[{"id":"os.docker","state":"problem"}]}`. The root-owned socket
`/run/anima-machine-check.sock` (`os/modules/machine-check.nix`), of the group of the daemon, runs it for each connection and takes no
request. The daemon reads it one minute after its start and then each 10 minutes, and sends it as `machineCheck` of
[K8](../contracts/daemon-push.md) Section 4. A new identifier goes into three lists: `check.rs` of `anima-osd`, `MachineCheckId` of
`daemon-core`, and the titles of the hub (`fleet/machine_checks/model.rs`). Until the last two have it, the hub shows it as unknown.

The command changes nothing. It asks Docker only when Docker runs, because systemd would start a stopped Docker for the
question. Each program has a fixed path, a cleared environment, a limit on its output and at most ten seconds. The exit code is 0 when the report is complete, also when it holds a problem.

## Proposed operation extension (OS3-R2; not implemented)

This section is the broader continuation design for C3/C4/C7, not an advertised version-1 capability. Only the diagnostic-job subset specified above is implemented in version 2; the remaining actions and authorization machinery below are not implemented. Review this extension before enabling mutations. Keep version 1 available during migration; add a separately negotiated version 2 only with its implementation and compatibility tests. The renderer decision is independent.

### Authority and process ownership

Keep `anima-osd` version-1 reads unprivileged. Do not give that account blanket sudo, systemd control or access to enrollment secrets. Proposed mutations use a separate root-owned executor and root-only Unix socket at `/run/anima-os-actions/control.sock` inside a canonical mode-0700 root-owned directory; socket mode 0600. Only the existing authenticated root console session may call it in normal product use. Check kernel peer credentials on every connection. A request cannot name its own user, role or authority. Root remains the host trust boundary; an operation ID is not an authentication credential.

The graphical renderer sends fixed typed actions to its authenticated adapter, never commands, executable paths, environment variables, unit names or arbitrary filesystem paths. The executor maps each permitted action to fixed OS capabilities. Passwords and confirmation are collected by the existing trusted local flow; arbitrary browser content cannot invoke that adapter. A future web renderer must prove this boundary before replacing Qt. Hub/remote/agent identities are not accepted by this endpoint; their authorization is a separate integration with the existing owner contracts.

The authenticated adapter opens a persistent root-only session channel. The executor issues its unpredictable session identity on that channel; it is not a renderer-supplied identity. Action connections must bind to that live channel, and only the adapter retains its session credential. Explicit lock/revoke or channel closure invalidates all unconsumed confirmations; a new unlock creates a new session. Executor restart also invalidates sessions. Accepted operations remain owner-readable after a fresh unlock. Locking the console closes the authenticated adapter and prevents new requests until unlock. It does not cancel an already accepted update. The executor owns work independently of pages and adapter lifetime. Reopening an authenticated session can read the same operation. Status/diagnostics must remain available while an action runs; they must not wait on the action queue or its subprocess. Closing the window must neither restart nor duplicate an action.

### Request and observation contract

Proposed request forms are `operation_start`, `operation_get`, `operation_list`, `operation_cancel`, `action_prepare`, and `action_confirm`. Every form has an explicit version and rejects unknown fields. No generic `execute` or free-form action exists. Start carries a client-generated random `request_id`, a fixed action and action-specific typed arguments. Get takes exactly one of a server-generated `operation_id` or the owner-scoped client `request_id`; cancel takes an `operation_id`. A request-ID lookup returns the same accepted record or `not_found`, never starts work, and permits recovery when the acceptance reply was lost. List is bounded and cursor-based. Replies distinguish rejection before acceptance from an accepted operation; transport timeout alone does not mean rejection.

The executor checks authority, arguments, capabilities, lock conflicts and storage before acceptance. It durably reserves the request ID and operation before starting side effects. A repeated request ID with the same normalized non-secret action arguments returns the same operation, including after an ambiguous timeout; different arguments return `request_conflict`. Scope IDs to the local owner, not the UI process. Do not promise exactly-once effects across a crash: persist intent, reconcile external state, and report uncertainty instead of replaying a destructive step.

First implementation bounds: request 16 KiB, reply 64 KiB, eight simultaneous socket exchanges, at most 32 accepted nonterminal records, list at most 32 summaries per page. Reject excess work explicitly as `busy`; never silently evict active records. Socket exchanges have bounded read/write deadlines; a long action returns acceptance promptly and runs outside the request task. Each action has its own finite deadline and cleanup policy. A client queries the known request ID after an ambiguous start; it does not automatically submit a new ID.

An operation snapshot contains: ID, action, monotonically increasing revision, state, phase, measured progress or null, cancellation availability, safe result/error, and a boot identity. Wall timestamps are informational; deadlines use monotonic time. States are `queued`, `running`, `awaiting_confirmation`, `awaiting_reboot`, `succeeded`, `failed`, `cancelled`, or `interrupted`. A phase is an action-specific enum, not raw subprocess output. A completed update download means staged, not installed. A reboot request means accepted for reboot, not a verified successful boot.

Poll snapshots initially (roughly once per second while visible, with bounded backoff on failure); streaming is not required for the first slice. Discard older revisions. A lost connection shows reconnecting while preserving the last-known snapshot, clearly marked stale. Unknown total bytes/time gives indeterminate progress. Show byte counts only when measured; never manufacture a percentage across unrelated download, verify, import and boot phases.

### Persistence, recovery and errors

The root executor owns private persistent state at `/var/lib/anima-os-actions`; the NixOS module must explicitly preserve this directory across the appliance's ephemeral root and verify that in a reboot test. No mutation service ships until that mapping exists. Use atomic replacement with file and parent-directory sync for durable intent and transitions. A journal write failure prevents the next side effect. Store no tokens, credentials, raw command output or complete client payloads. Keep at most 256 terminal summaries for seven days; clean them without removing pending/recovery records. Bound each record to 16 KiB and fail closed on corrupt/oversized records. On saturation, reject new work and retain evidence for repair.

A request key is retained with its operation. After a retained terminal key expires, no automatic retry is permitted: the UI must re-observe system state and obtain a new user action. This is bounded deduplication, not indefinite exactly-once delivery. Secret-bearing requests are deferred from the first job slice; their future schema must specify secret lifetime and retry identity without persisting a password or reusable password digest.

On restart, inspect each nonterminal record before accepting conflicting work. A safe read may be reissued. A download may resume only after verifying its source identity and retained partial bytes. Activation/boot selection, disk writes and enrollment are never blindly replayed. Reconcile against the authoritative update/install/enrollment state; where that cannot establish an outcome, record `interrupted` with `recovery_required` and retain the resource lock until recovery resolves it. Reboot-spanning update acceptance comes from the existing health/rollback authority, never merely from the executor returning.

Safe error codes include `invalid_request`, `unsupported_version`, `not_authorized`, `unsupported_action`, `busy`, `request_conflict`, `not_found`, `confirmation_expired`, `stale_target`, `cancel_not_allowed`, `dependency_unavailable`, `timed_out`, `insufficient_space`, `verification_failed`, `interrupted`, and `recovery_required`. Each reply states whether an operation was accepted, supplies its ID when it was, and separates retryable transport failure from an action that requires review. The UI maps these codes to actionable text and keeps diagnostics reachable. Logs contain operation/action/phase/error codes, not raw child output or secrets.

### Confirmation, locks and cancellation

A boolean supplied by arbitrary UI content is not durable consent. `action_prepare` returns a short-lived, single-use confirmation bound to the authenticated local session, exact action, observed target identity and current operation revision. The trusted UI shows that target and its consequence. `action_confirm` also carries a client request ID. In one durable transaction, consume the confirmation and reserve its operation before performing effects. An identical retry in an authorized session returns that operation, even though its confirmation was already consumed; changed action/target arguments conflict. Request-ID lookup also recovers a lost confirmation reply. Deduplication precedes rejection for an already-consumed confirmation. An unaccepted expired confirmation, changed target, reuse with a different request ID, lock or session loss requires preparation again. The executor rechecks target identity and exclusive access immediately before the effect. Preparation does not authorize unrelated later actions.

Locks represent actual OS resources, not pages. Preserve the existing enrollment and update locks throughout migration so Python and Rust cannot both execute the same action. For the first wrapper stage, the existing Python updater remains the sole owner of `/run/anima-update.lock`; Rust must not hold that lock and then invoke the helper, which would fail its own lock acquisition. Rust reserves a queued intent, invokes the fixed helper, and treats lock contention as a pre-effect rejection, not permission to bypass the lock. Before moving mutation steps into Rust, extract the updater into a library that does not acquire the lock plus a CLI that does: the executor acquires it once across reconciliation and effects, and the legacy CLI acquires the same lock for its own call. Never expose a client-selectable skip-lock mode. Atomic read-only status snapshots bypass the mutation lock after that refactor; until then the legacy helper can report busy, and version-1 diagnostics remain independently available. Update staging, boot activation/rollback and storage mutation share a maintenance exclusion; ordinary status reads bypass it. Each executor adapter documents lock acquisition order and releases locks only after its child has exited and recovery state is durable. A process crash must not leave an apparently free resource with an unknown pending effect; recovery runs before new conflicting acceptance.

Cancellation is a request, not a terminal state. The operation reports `cancelled` only after supported cleanup completes. Phase transition and cancellation arbitration happen under the same operation lock; a cancellation that loses to a non-cancellable phase returns `cancel_not_allowed` with the current snapshot. No force-kill fallback is exposed to users.

| Action family | Proposed phases and completion | Cancellation / retained authority |
| --- | --- | --- |
| Diagnostic collection and update check | queued → checking → result | First job slice; cancel bounded reads, leave host configuration unchanged. Existing signed-feed verification still owns release validity. |
| Update download/stage | checking → downloading → verifying → importing → staging → staged | Cancel before importing, after the active reader stops and partial output is cleaned. Import/stage are non-cancellable in the first migration. Preserve signed feed, declared-size caps, space reserve, previous boot entry and state format. |
| Activate/rollback | prepare → confirm → selecting boot → awaiting reboot → accepted or rolled back | No cancellation after boot selection starts. Explicit restart consent and current update health authority remain mandatory. Do not equate process activity with usable graphical/network health. |
| Network scan / connect | scanning; later connecting → observed result | Scan is the next safe adapter after jobs. Connect requires its own credential and network-loss contract; do not claim a failed request restored the prior connection. |
| Display preview | applying → awaiting confirmation → kept or reverted | Preserve the backend's 15-second timed revert. Page loss, session loss or executor restart must revert an unconfirmed preview. A generic persistent job must not keep an unsafe orientation. |
| Enrollment | preparing → exchanging → persisting → observed enrollment | Migrate only after identity/secret/recovery review; preserve enrollment lock and existing-ownership refusal. Do not repeat token exchange after ambiguous failure. |
| Installer / recovery / erase | target review → explicit confirmation → writing → verifying → result | Last migration. Preserve whole-disk identity checks, target recheck and exclusive writer. No cancellation once destructive writes begin unless the installer defines a safe point. |

### Next executable slices and release gates

1. Implement the persistent job engine with **read-only diagnostic collection only**, keeping the unprivileged service and version-1 clients working. This proves acceptance, observation, deduplication, cancellation, restart reconciliation and bounded retention without granting root mutations. Use a separate service-owned persisted directory for this unprivileged trial; do not share the root executor's journal.
2. Add read-only signed update check through a narrow adapter. The current Python entry point requires root and acquires the update lock even for check/status; it cannot simply be called by the unprivileged job service. First extract signed-feed reading/verification into a side-effect-free adapter with explicit read access to a non-secret update summary, bounded network/output limits and no credential paths. Otherwise keep this slice on the existing authenticated privileged path. Do not grant the unprivileged service sudo access to the current updater. Make Diagnostics and update-check UI observe real jobs, with honest phase/error states and navigation remaining usable. Keep layout/navigation redesign in C5a.
3. Review the root executor and trusted confirmation boundary, then migrate download/stage behind the existing update lock. Do not remove Python until parity, interruption and rollback checks pass.
4. Migrate activation/network/display/enrollment in separate reviewed slices; installer and recovery remain last. No generic shell bridge, broad sudo grant or UI rewrite is a shortcut through these gates.

Required behavioral proof before any mutation rollout: unauthorized peer rejected; same-ID retries do not start another action; changed arguments conflict; disconnect/reconnect retains the operation; crash between durable intent and side effect never blindly replays; corrupted/full journal prevents new mutation; stale confirmation refuses changed target; Python/Rust lock contention excludes a second writer; cancel/phase race yields one truthful result; status remains responsive under a stalled action; reboot reconciliation reports accepted versus rolled back accurately. Existing GUI/hardware acceptance remains open. This design is not evidence that these behaviors are implemented.

## Native graphical session (OS3-R4)

`anima-os-session` replaces the privileged Python adapter behind the existing Qt/WebChannel shell. It is a separate root-only stdin/stdout process launched after local owner authentication; it does not grant mutation authority to the unprivileged `anima-osd` socket service. Requests retain the graphical bridge's `{id,op,args}` shape, one JSON line in UTF-8 of at most 65,536 bytes with its line end. The unlock reply publishes this number as `requestBytes`. The bridge refuses a longer request before it sends it, with an error for that request. The session forgets a line that is too long up to its end, answers with the id `invalid`, and goes on. A line without its end is not a request; replies retain `{id,ok,value|error}`. Eight requests may be active, with at most one mutation. Status, display inventory, update status and diagnostics remain available while a mutation runs. Conflicting mutations fail promptly rather than queueing an unexpected later action.

Network control uses fixed NetworkManager commands. Enrollment uses the existing account/device flow and private link/daemon interfaces, sends enrollment secrets over stdin, refuses replacing an enrolled owner and serializes across sessions. The isolated provider browser has no native bridge. TLS verification is mandatory, redirects and environment proxies are disabled, and an administrator-provided `SSL_CERT_FILE` may add trusted enterprise roots. No production account is used in the synthetic HTTPS/Unix-socket VM test.

The retired Python adapter and its enrollment, Wi-Fi and diagnostic modules
have been removed. The native account fixture covers paginated device reuse,
new-device defaults, token revocation after failed enrollment, owner refusal,
and concurrent sessions. The Qt bridge continues to start the Rust session
through the authenticated installed wrapper.

Display changes retain a private preview record and an independent systemd timer. A killed graphical/session process cannot cancel the 15-second restore. Keeping a preview checks its identity, deadline and current orientation before persisting it. The installer uses the same native display controller through fixed CLI actions. Power and update activation require the existing explicit graphical confirmation. Updates retain their own writer lock and durable boot state; closing the UI does not cancel an already-authorized download. Installation accepts a bounded confirmed disk-identity request from Calamares and keeps a separate writer lock.

The Qt/Python graphical presentation and Calamares binding remain. This does not claim that every privileged operation has migrated into the version-2 diagnostic journal, or that a Rust port removes the browser engine. Run `session`, `sessionAccount` and `vm` in `control-build.nix` for disposable native integration checks; `installer-vm.nix`, `update-rust-vm.nix` and `update-boot-vm.nix` cover their separate disk/boot boundaries. Physical hardware and real-account acceptance remain in `docs/need-human-testing.md`.

## Files in a shared folder

`anima-os-folders request` reads one JSON request on standard input (under 64 KiB with its line end) and prints the reply of the folder broker: `{"version":1,"ok":true,"data":{...}}` or `{"version":1,"ok":false,"error":{"code","message"}}`. It exits 0 only when `ok` is true. A request that is too long or not valid gives `bad_request`, and a broker that does not run gives `not_running`. File names never pass through the command line. Unknown fields are refused.

| `action` | Fields | `data` |
| --- | --- | --- |
| `list-files` | `id`, `path`, optional `after` | `entries` (`name`, `kind`: `folder`, `file` or `other`, `bytes` or null, `changedAt` in Unix seconds or null), `next` or null, `unreadable`, `hidden` |
| `make-directory` | `id`, `path` | `{}` |
| `move-file` | `id`, `from`, `to` | `{}` |
| `remove-file` | `id`, `path`, `kind` (as `list-files` showed it), `confirm` (the last part of the path) | `{}` |

A path is relative to the folder, with parts joined by `/`; an empty path is the top. Empty parts, `.`, `..`, NUL, parts over 255 bytes and names that start with `.anima-` are refused. The kernel resolves each path below the open folder, through no link and no mount. A link is `other`: it can be moved or erased itself, and it is never followed.

A page has at most 200 entries, folders first, then by name. Give `next` back unchanged as `after`. `unreadable` counts the names in the whole directory that are not UTF-8. `hidden` counts the names in the whole directory that start with `.anima-`; a directory with one is not empty. A directory of more than 200,000 names is refused with `too_many`. A listing does not wait for maintenance; the other three requests do.

`move-file` stays inside one folder and never replaces. `remove-file` erases for good, a directory with all that it holds; restore points keep their copy. When the thing at the path is of another kind now, it answers `changed` and erases nothing. A folder in Removed answers `in_use`.

`remove-file` and `purge` stop after about one minute with `unfinished`. Part is erased then. The item is still there under its name, or the folder is still in Removed, and the same request again goes on. Other requests and maintenance can run between. An erase that fails can also be partial.

The broker does not carry out a request whose caller closed the connection before its turn. A caller that closed only its sending side still gets its reply.

A folder made from a restore point does not get the `.anima-bring-*` names at the top of that point: they are copies that were not complete. The point keeps them.

`create` (`name`, `limitBytes`) and `restore-point` (`id`, `point`, `name`) take an optional `requestId`, a UUID. The same `requestId` again gives the `id` of the folder that the first request made.

`removed` in `list` and `show` is null or `{at, lastDay, days, eraseBegan}`. When `eraseBegan` is true, the folder cannot come back, and the server finishes the erase at the daily run or the next start of the broker. `purge` can be sent again.

`changedAt` is null when the time is before 1970 or after 8,640,000,000,000 seconds.

Codes beside the existing ones: `bad_path`, `not_a_folder`, `changed`, `unfinished`, `erase_began` (`undelete` of a partly erased folder), `not_running`, `too_many` (20 restore points made by hand, 100 folders, 200,000 names in a directory) and `limit_below_use` (`set-limit` below the used space). `not_found` and `name_taken` are also used for files.

`list` and `show` also give `lastPointAt`: the time of the newest restore point in Unix seconds, or null when there is none or its time is not known. Points of a running copy do not count.

### Daily restore points and low space

The server makes one restore point of each folder every day at about 02:30 (`anima-folders-daily.timer`) and keeps the newest of each of the last 7 days and 4 weeks that have one. It is on by default, also on a server that gets it with an update; the NixOS option `services.anima-folders.dailyRestorePoints` turns it off. A restore point is on the same drive, so it is not a backup.

Space is low when less than the reserve is free: a tenth of the drive, at least 5 GiB and at most 50 GiB. Then the server removes daily points by itself, the oldest first, until the reserve and a quarter of it are free. It looks every 15 minutes (`anima-folders-room.timer`, `anima-os-folders make-room`) and before and after the daily work of each folder. One point goes at a time, and the next one only after Btrfs gave its space back. The server never removes by itself: a point that a person made, the newest point of a folder, a point younger than 48 hours, the point of a running copy, or a point of a folder that a copy uses now. It stops when three points in a row gave back less than a hundredth of what is missing, and the counts show less than a tenth of it in the points that may go. Bytes count there only when no point that stays holds them; for a folder that was restored from a point, or whose point was restored, only the bytes that the drive counts for one point alone. It goes on when that changes.

On a day with low space the new point of a folder takes the place of its oldest daily one. When that one is younger than 48 hours, when there is none, or in the state `other_files`, nothing is replaced and no point is made (`no_space`).

Which daily points are the newest is the order in which they were made, not their dates: after a clock that was ahead, the new points stay and the wrong ones go in their turn. The point of a copy goes by itself only when the daily work saw it on more than seven days and no backup runs.

`list`, `show` and `list-points` leave out a point as soon as the server deleted it, and `restore-point` from it answers `not_found`. The record names it until the delete is written to the drive. A power loss before that can bring the point back, and then it is shown again.

A removed point counts as gone also when the drive has no space to write the folder record; the record is written later. For this the server keeps a file of 16 MiB (`/persist/anima-folders/spare`), which it gives up when a write of the record fails, and makes again when enough is free. Another program can take that space first; then a person must delete something.

A daily point does not count in the space that folders promise, because it goes when space is low. A point of a person does.

The folder service makes one change at a time, in the order in which the requests came. Only `list` does not wait for its turn: it shows the folders as the last whole change left them, with the used and free space of this moment. A change is in each `list` that is asked after its answer, except the name of a folder, and whether it is in Removed or erased, while the sharing broker does not agree (see People and sharing on the home network). `changeSeconds` of `list` is null, or for how many seconds the oldest change waits or runs that this list does not show, or for how long the sharing broker does not agree. A caller that did not wait for the answer of its change cannot tell from a `list` with a number there that the change was not made. Each other request waits for the changes before it, `show`, `list-points` and `list-files` too. When 64 requests wait, one more gets `busy`.

Daily points are fast enough with full quotas (R-992) in the VM test `dailyPoints`, with 120 operations a second and 12 folders of 5,000 small files: run 52900970498 (commit `a5fb048302`) answered YES, and `list` took at most 1.7 s (limit 5). Run 52891379907 (commit `876bbbe848`) had answered NO with 5.5 s, because `list` still waited for the daily work of a folder then. No real hard drive was measured.

| `action` | Fields | `data` |
| --- | --- | --- |
| `daily` | `id` | `{}`. The daily work of one folder. `copying`: a backup reads the folder or Bring over fills it now |
| `make-room` | none | `step`: `removed` or `waiting` (ask again after a moment), `enough`, or `kept` (space is low and nothing more goes) |
| `note-missed` | `id`, `code` | `{}`. The daily run gives the reason of a day with no point. It does not wait for maintenance |

`daily` and `make-room` need a clock that a time server set (`clock_not_set`), and change nothing before that.

`list` and `show` give for each folder `daily`: `lastAt` (the time of the newest daily point, or null), `missed` (null, or `code` and `at`), `removedForSpace` (how many points went because space was low) and `removedForSpaceAt` (the last time, or null). `missed.code` is `busy` (maintenance), `copying`, `clock_not_set`, `no_space`, `missing` (the files are not on the drive) or `failed`; `missed.at` is null when the clock was not set. The next daily work that succeeds clears `missed`.

`list` also gives `room` for the drive of all folders: `state`, `since` (when the state began, or null), `freeBytes`, `lowBelowBytes` and `enoughAboveBytes` (null when they cannot be read). `state` is `enough`, `removing`, `other_files` (space is low, and the restore points do not hold what fills the drive, so they are kept), `kept_points` (space is low, and what fills the drive is in points that the server keeps, the newest ones or those of a person, or the counts of the drive do not tell it) or `no_more_points` (space is low, and only points are left that the server does not remove). It is the state at the last look, and `freeBytes` is of this moment.

These facts are in `/persist/anima-folders/daily.json`, beside the folder record. An older version ignores the file, and a damaged one starts again empty.

## Bring over

`anima-os-bring-over` copies folders from a USB drive or an old server (SMB 3.0 or later) into one shared folder. It never changes the source. Only root can run it. It reads one JSON object of at most 1 MiB on standard input and prints `{"version":1,"ok":true,"data":{...}}` or `{"version":1,"ok":false,"error":{"code","message"}}`. It exits 0 only when `ok` is true.

| Command | Input | `data` |
| --- | --- | --- |
| `sources` | none | `drives` (`id`, `name`, `filesystem`, `bytes`, `model`, `usable`, `reason`) |
| `probe` | `address` | `address`, `services` (`["smb"]`) |
| `browse` | `source`, `path`, optional `after` | `entries` (`name`, `kind`: `folder`, `bytes`: null), `next` or null, `unreadable` (folders whose name is not a usable text) |
| `start` | `requestId`, `source`, `items` (`path`, `skip`), `folder` | `job` |
| `status` | none | `jobs`, `unreadable` |
| `approve`, `pause`, `resume`, `cancel`, `dismiss` | `job` | `{}` |

`source` is `{"kind":"drive","id"}` or `{"kind":"server","address","name","password"}`. `recover` and `run JOB` are only for the systemd units.

Each path starts at the top of the source; on a server the first name is the share. For a server, `browse` with an empty path lists the shares. The item path `""` is everything at the top of a drive, with its loose files; it is then the only item, and a server refuses it. A request has at most 100 items and 1000 parts to leave out. The same `requestId` gives the same job and never a second copy.

A job is `checking`, `ready`, `copying`, `paused`, `done`, `failed`, `cancelled` or `interrupted`. It has `id`, `state`, `from` (`kind`, `name`), `folder`, `items`, `skipped`, `placed` (items that have their name in the folder while the rest does not), `check` (`files`, `bytes`, `freeBytes`, `fits`, `left`, `leftCount`, `warnings`), `changed` (null, or `files`, `bytes` and `leftCount` of the check that was approved before), `done` (`files`, `bytes`), `error`, `cut`, `createdAt` and `endedAt`. Each list has at most 100 entries, and all lists together have a limit in bytes; `cut` is true when one was shortened, and `leftCount` is always the true number. Nothing is written before `approve`.

A job shows `ready` only when it takes an approval; until then it is `checking`. A job whose unit was asked to start shows the step that comes next, not `interrupted`, for at most 60 seconds. `approve` answers `busy` while another copy starts. A job that has work and no unit is `interrupted`; the 60 seconds start again when the unit fails because the journal is busy.

The state `done` means that the last pass found and copied exactly what the person approved, that each file was read back from the drive of this server with the SHA-256 of the bytes read from the source, and that the source file did not change while it was read. In any other case nothing more gets a name, the copy is kept, and the job is `ready` again with the new check and `changed`. The next `approve` copies only the rest. When a name is taken while the files get their names, the rest stays in the private folder and the job is `ready` again. A cancel keeps what is in `placed`.

`cancelling` is true from an accepted `cancel` until the job ends. `cancel` is accepted in each state before the end; items that have their names stay and are listed in `placed`, and if all have them the job ends `done`. `pause` acts only while files are copied. `resume` continues an interrupted job and each resting job that is not `ready`.

A cancel while files get their names is tried again when the folder service does not answer. After that the job is `interrupted` with `cancelling` true; `cancel` is accepted again, and `resume` is not. A restart of the server goes on with the cancel. Only when the drive of the server is too full to keep the wish can a restart lose it.

When the folder reaches its limit, also while files get their names, the job is `interrupted` with `no_space` and keeps its copy. `check.freeBytes` and `check.fits` show the room at that moment, and `resume` answers `no_space` until there is more. When the drive of the server is full while files are copied, the job is `failed` and its copy is removed. While files get their names, the job is `interrupted` with `no_space` and the copy stays. A cancel then ends only after there is some room on that drive. When the source has nothing of the choice any more, the job is `ready` with the error `not_found`, and `approve` answers `not_found`.

Names that start with `.anima-` are not copied and are listed as `bad_path`. A file whose size changes again and again is listed as `changing`.

FAT, exFAT, NTFS and servers give no proof that a file is unchanged, so after an approval, a pause or a restart each such file is read again at the source and compared with the copy as the drive of this server gives it back. Within one run, a file of a server is known by its size, its times and its number: a program that changes a file and puts back its size and time on a server that keeps no change time is not seen. Windows can also write the time of an open file late. Close the programs at the source before the copy.

The kernel writes the address and the share name of an old server to the system log, never the user name or the password.

`unreadable` counts jobs whose record is damaged; `dismiss` removes one by its id, with its password and its partial copy.

Codes in `left`: `link`, `special`, `bad_path`, `name_taken`, `no_access`, `other_drive`, `system`, `unreadable`, `changing`, `not_found`. Codes in `warnings`: `not_closed_well` (the newest files of the drive can be missing: ext2, ext3 and ext4 without a journal, Btrfs, FAT, exFAT and NTFS, also when Windows only sleeps) and `part_not_found` with `path` (a part to leave out has no such name any more). Error codes: `not_private`, `no_answer`, `sign_in_refused`, `old_protocol`, `not_found`, `name_taken`, `no_space`, `source_changed`, `source_gone`, `not_closed_well` (the drive was not ejected and must first be closed on the computer it came from: ext3, ext4 and XFS; or a chosen folder is missing on a drive that was not closed well), `busy`, `bad_path`, `not_ready`, `too_many`, `bad_checksum`, `bad_request`, `folders_unavailable`, `failed`.

Only private and link-local addresses are used, and a name is resolved once for each job. A password is only in a root-only file while its job is open, and is deleted when the job is done, failed or cancelled. An interrupted job keeps it, so that it can go on. An existing name is never replaced. One copy runs at a time.

## Shared folders and bringing files over in the console

The console session gives the `folder-*` operations to `anima-os-folders request` and the `bring-*` operations to `anima-os-bring-over VERB`. Each request is one JSON object on standard input; no argument holds text of a person. The session checks the shape and the size first and refuses unknown fields. `folder-remove`, `folder-purge`, `folder-point-remove` and `folder-file-remove` need `confirmed: true` and the typed name in `confirm`, which the program compares.

The session shows its own sentence for each error code, never the message of a program, also for a failed job in `bring-status`. The password of an old server is only in the request and on the standard input of the program; the session clears its copies. The action history keeps the kind of the change and no name.

Folder reads have 15 seconds (the list of all folders 10) and bring-over reads 30. `jobs` and `home` wait at most 5 seconds for the bring-over status. A job that is checked or copied is work in progress; one that is ready, failed or interrupted needs a person. These rows have no name. A status that cannot be read, or a state that is not known, makes the list incomplete. `lastPointAt` and `skipped` are null when an older program does not give them.

`folder-file-remove` also needs `kind` (`folder`, `file` or `other`), which is what the person saw. The program refuses with `changed` when it is something else now, and with `unfinished` when it stopped before all was erased. The program stops an erase after one minute, and the session waits 120 seconds for its answer.

`hidden` of `folder-files`, `unreadable` of `bring-browse`, and `changed` and `check.warnings` of a job are null when an older program does not give them. The session adds `check.words`: one sentence of its own for each code in `left` and `warnings`. When `bring-status` counts records that it cannot read, the list of work is incomplete. A copy that goes back to `ready` needs the person again and keeps its one row.

`folders` says that this version has no shared folders when the program is absent. The words for a code can depend on the operation: `name_taken` for `folder-undelete`, `unfinished` for `folder-purge`, and `too_many`. `source_changed` and `not_found` have other words in a failed job than for a refused request.

When a change reaches its time limit, the session says that it may still finish and that the person must look at the list first. A late read of the folders says that the folder service does not answer yet and may still be busy with a change. The session does not know which of the two it is. A late read of the bring-over program says that it timed out.

`eraseBegan` in `removed` of a folder and `cancelling` of a job are null when an older program does not give them.

`folder-create` and `folder-point-restore` take an optional `requestId` (a UUID). The same one again gives the folder that the first request made, also when the name or the limit is different now. An older program refuses the field with `bad_request` before it does anything; the session then asks once more without it, and a repeated request can be refused with `name_taken`.

A job with `cancelling: true` is work in progress with the step `cancelling`, and does not need a person. When it is `interrupted`, the cancel stopped half way: it needs the person, who can cancel again. A `ready` job with the error `not_found` has the step `nothing-left` in place of `ready-to-copy`: the person can only cancel it.

`folder-rename`, `folder-remove` and `folder-undelete` can also change a share, so a change of a folder has 90 seconds and `folder-purge` 150. `still_shared` has its own sentence: the change is saved, the server tries again by itself, the person may try again too, and restarts the server when sharing does not follow after some minutes.

`room` and `changeSeconds` of `folders`, and `daily` of each folder, are passed on as the program gives them; an older program does not give them, and the page then says nothing about them. While `changeSeconds` is a number, the page Folders says that a change is not finished and reads the list again every three seconds. After a late answer to `folder-point-add` it takes no second one for that folder before `folder-details` answered again. `no_space` has its own words for `folder-create`, `folder-set-limit`, `folder-undelete`, `folder-point-add` and `folder-point-restore`.

## Sharing and the people of a copy in the console

The console session gives the `sharing-*` operations to `anima-os-sharing request`. They follow the rules of the section above: one JSON object on standard input, the shape and the size checked first, unknown fields refused, a sentence of our own for each code, and no name in the action history.

| Operation | Arguments | Kind |
| --- | --- | --- |
| `sharing-list` | none | background, 30 seconds |
| `sharing-suggest-password` | none | read, 30 seconds |
| `sharing-person-add` | `name`, `password`, `folders`, optional `requestId` | change |
| `sharing-password-set` | `person`, `password`, optional `requestId` | change |
| `sharing-folders-set` | `person`, `folders` (the whole list), optional `requestId` | change |
| `sharing-person-remove` | `person`, `confirm` (the typed name), `confirmed: true`, optional `requestId` | destructive |
| `sharing-network-set` | `network` (`interface` and `router`, never null), optional `requestId` | change |
| `sharing-network-clear` | `confirmed: true`. It sends `set-network` with null | destructive |

A change has 90 seconds. A request for the network that leaves the network out is refused, so it can never end sharing. The answer of a change is made new from `id` and `state`, so nothing else of the program passes. `sharing-list` and each change have `words`: our sentence for the state. A state that this version does not know is `unknown`. A password is only in the request and on the standard input of the program; the session clears its copies. Only `sharing-suggest-password` answers with one.

`backup-people` (`copy`) gives the answer of `anima-os-backup people`. `backup-people-restore` (`copy`) starts `restore-people` with a new job identifier and waits at most 210 seconds; its answer is `state` and `words`.

The page Sharing is a page of Folders. With the state `still_open`, or one that the page does not know, it never says that nobody can connect. When it is not known whether people open a folder, its new name and its removal warn with "If people open this folder from other computers". It says before a change that connections drop when a right, a password, a person, or the name of a shared folder is taken away. It shows a suggested password one time, as text that is never in the markup and that goes when the dialog closes.

## Two-drive protection in the console

The console session runs `anima-os-storage` for the `drive-*` operations (OS3-R42). Only the unlocked local session has them: there is no hub, API, CLI or MCP path. Unknown fields are refused before the program starts.

| Operation | Arguments | Program | Kind |
| --- | --- | --- | --- |
| `drive-job` | none | `operation status` | background, 45 seconds |
| `drive-look` | none | starts `anima-drive-health.service` and waits for it; `drives` then has the new reading | background, 190 seconds |
| `drive-plan` | `kind` (`protect` or `replace`), `drive` (the `id` in `drives`) | `protect plan` or `replace plan` | background, 90 seconds |
| `drive-erase` | `kind`, `plan`, `drive` (`model` and `serial` from the plan), `lastFour`, `confirmed: true` | `protect apply` or `replace apply`, with the plan, the model and the serial on standard input | destructive, 90 seconds |
| `drive-resume` | none | `operation resume` | change, 45 seconds |

The answers are those of the program. `drive-job` also has `start`: how this server started, from `/run/anima-drives/state` (`single`, `both`, `alone`, `joining`, `stopped` or `unknown`). The saved reading of the drives can be from before the start, so the page trusts `start` and the job first.

`drive-erase` compares `lastFour` with the end of the serial number, in small or capital letters, before it runs the program. A serial number of four characters or fewer is typed whole. Characters that do not fit give the code `last-four`, and the plan stays valid.

`drives` and the saved reading have `readOnly: true` at the top level while the system drive takes no more writes, also without a job; otherwise the field is absent. The protection is then `degraded` with `canLose` 0, unless the server has one drive by choice. The kernel does this when it cannot write to two drives at once, as when a new drive is lost during a repair. The job then ends with the code `server-read-only`. Only a restart ends this state, and a person decides it: `restart` works without its records, and the job ends or goes on by itself after the start.

Exits 3 (refused), 4 (busy) and 5 (the plan is too old or does not fit any more) give a reply with `code` next to `error`: `{"id","ok":false,"error","code"}`. The code is that of the program; without a usable one it is `refused`, `busy` or `plan-changed`. Other failures have no `code`, and the page then does not claim that nothing was erased. The page has its own words for each code (`os/console/drive-words.js`), and the console checks fail when a code of the program has none. The action history keeps `drive-erase` and `drive-resume` without the drive.

In `drives`, a missing drive with `ofSystem: true` held one of the two copies of the system. A missing data volume does not have it.

## People and sharing on the home network

`anima-os-sharing request` reads one JSON request on standard input (under 64 KiB; `preview-people` and `restore-people` under 9 MiB) and prints the reply of the sharing broker: `{"version":1,"ok":true,"data":{...}}` or `{"version":1,"ok":false,"error":{"code","message"}}`. Only root can use it. It exits 0 only when `ok` is true. Unknown fields are refused. A password is only in the request, and in the reply to `suggest-password`: it is never in another reply, an error, a log, an argument or the environment.

| `action` | Fields | `data` |
| --- | --- | --- |
| `list` | none | `state`, `network`, `networks`, `people`, `folders` |
| `add-person` | `name`, `password`, `folders`, optional `requestId` | `id`, `state` |
| `set-password` | `id`, `password`, optional `requestId` | `id`, `state` |
| `set-folders` | `id`, `folders` (the whole list), optional `requestId` | `id`, `state` |
| `remove-person` | `id`, `confirm` (the name of the person), optional `requestId` | `id`, `state` |
| `set-network` | `network` (`interface` and `router` as `list` showed them, or null, which ends all sharing), optional `requestId` | `id`: null, `state` |
| `preview-people` | `record`, `folders` (a list of `{"from","to"}`) | `people`, `present` |
| `restore-people` | `record`, `folders` (a list of `{"from","to"}`), optional `requestId` | `id`: null, `state` |
| `suggest-password` | none | `password` |
| `follow` | none; the folder broker sends it after a change of a folder | `state` |

`folders` in the requests for one person is a list of `{"id","right"}` with the right `read` or `write`. A request does all of its change or nothing. The same `requestId` (a UUID) again changes nothing more and gives the same `id`; the last 64 changes are kept.

In `list`, `network` is null or the chosen `{interface, router}`. An entry of `networks` has `interface`, `kind` (`cable` or `wifi`), `address`, `routerAddress`, `router` (its hardware address, or null when it does not answer) and `home`. A person has `id`, `name` and `folders`. A folder has `id`, `name`, `state` (`ready`, `removed` or `bad_name`) and `people` (how many may open it). It can take 10 seconds, because it asks each router.

`state` is `off` (nothing is shared with anybody), `no_network` (nobody chose the home network), `away` (the server is not at home now, or the router does not answer), `on`, `failed` (nothing is shared; the server tries again every 15 seconds), or `still_open` (something failed and the connections could not be ended, so people can still have access; only `list` has it, and it stays until a later look closes all). A change that gets a state in its reply is saved, so a caller must show the state too.

A reply comes after access has ended: a password, right, folder or person that is taken away ends each open connection, also those of other people, and their computers connect again. What only adds access ends no connection. The code `still_open` means that the server could not end the connections, and `list` then has the state with the same name. The change is saved then, except that `add-person` and `restore-people` can get this code before anything is saved: a new person can get the account of one who was removed, so all earlier access has to end first. A caller asks for a restart of the server, and for a look at the list after these two.

Sharing runs only on a real network card with a private address and a router, and only while the router has the hardware address that it had when a person chose the network. On any other network, and until the router has answered, all is closed. The router is asked at each look, every 15 seconds. Another address closes all when the router gives it a second time, at the same look. A router that does not answer is borne for 45 seconds after its last good answer, so all closes after 45 to 60 seconds, however many requests come between. After that the next good answer opens again. A new router must be chosen again.

Only IPv4 is open. Without a new look the kernel closes the ports after 60 seconds, and at once when the server has another address. Samba does not start without the table `inet anima_shares`. When the table goes away while Samba runs, the next look, within about 15 seconds, ends each connection and starts Samba behind a new table; until then only the firewall of the system is in front of it.

A person has a name of 1 to 32 letters, digits, spaces and `-_.'`. Capital letters make no difference. A password has 12 to 128 characters. One of a few common words, of repeats or rows, or of the name of the person with less than 4 other letters is `weak_password`. A sign-in that failed is in the journal of `anima-samba` with the typed name and the address, never the password. There is no limit on the tries. Nobody can change a password over the network. `suggest-password` makes a new one from the random numbers of the kernel: 16 small letters and digits in groups of four, such as `k7mw-9hqx-t3ra-vd5n`, without `i`, `l`, `o`, `0` and `1`. The server does not keep it, and it counts only when a person sends it back. The hyphens belong to it. There are at most 32 people. A share has the name of its folder; a name of more than 64 characters, one with other ASCII signs than `-_.'()&!@~`, one with the letter `İ` or `ẞ`, or one that Samba uses itself is `bad_name` and is not shared.

Codes: `not_found`, `name_taken`, `bad_name`, `bad_folder_name`, `bad_password`, `weak_password`, `too_many`, `in_use` (the folder is in Removed), `not_confirmed`, `changed` (the server is not on that network now), `still_open`, `has_people`, `bad_copy`, `not_running`, `bad_request`, `failed`.

A folder that is renamed, removed, put back or erased changes its share before `anima-os-folders` replies. When that cannot be made sure, the change of the folder stays and the reply is `still_shared`. Until the sharing broker agrees, `changeSeconds` of `list` is a number, and `list` shows each folder with the `name` and `removed` that were agreed last. An erased folder stays in the list, without points. All else in the list is new. A folder that is made meanwhile is in the list with its first name; its request gets the normal answer, because nobody can open the folder yet. `show` is always the folder as it is now, so a program takes the name for a `confirm` from there. The sharing broker is asked again about 15 seconds after each refusal, and with each change of a name or a place, so a caller does not have to repeat the change; the same `rename` again gets a good answer only when the sharing broker agrees. Only after a start of `anima-os-folders` is no earlier state known: `list` then shows the record, with a number in `changeSeconds` until the sharing broker agreed for the first time. When the sharing broker does not run, only a stopped Samba is proof. A folder made from a restore point is shared with nobody. Wait up to 90 seconds for the reply of a change in either program. The question to the sharing broker takes at most 60 seconds for a change and 10 seconds when `anima-os-folders` asks again by itself. So while the sharing broker hangs, one change needs up to 70 seconds and the time of its own work on the drive, and each change of a name or a place that waits before it adds up to 60 seconds more. The 90 seconds can then be too short. A change whose caller left while it waited is not made. One that had begun is made, and `show` tells.

The record `/persist/anima-sharing/people.json` holds the NT key of each password, because SMB needs it. That key opens the shares like the password itself. Only root can read it. The encrypted backup of the server holds it (R-997), and no other copy: the plan, the lists and the restore of files never show it. Files in a shared folder belong to `anima-files`, whoever wrote them. The directory `data` of each folder, shared or not, has one more entry in its access list: `user:root:--x`. Samba needs it to close a share, because it runs without the right to pass the modes of files. It lets root enter the directory, not list or change it. Nothing below `data` gets it, and the rights of `anima-files` and of applications stay the same.

### People in the backup of a server

Only `anima-os-backup` sends `preview-people` and `restore-people`. `record` is the text of `people.json` of the earlier server. `folders` says which folder of this server (`to`) came from which folder of the earlier one (`from`). All people come, with new identifiers, or none. A person gets the rights of the earlier server on the folders in that list, and no others; a folder in Removed, or with a name that no share can have, stays closed until that changes. The network, the identifiers, the accounts and the requests of the earlier server do not come. A server that has a person already refuses it with `has_people`, and there is no way to overwrite or mix. A record that is damaged, of another version or not as this program writes it is `bad_copy`, and nobody is added. `preview-people` changes nothing: `people` has a `name` and `folders` of `{"from","right","to"}`, where `to` is null for a folder that did not come back, and `present` is the number of people that the server has now.

`anima-os-backup` has two commands for it. Both take the identifier of a copy of the server settings:

| Command | `data` |
| --- | --- |
| `people COPY` | `copy`, `people` (`name` and `folders`), `present`. A folder has the `id` and the `name` of the earlier one, `right`, and `folder`: the `{id, name}` here, or null |
| `restore-people COPY [--job ID]` | `job`, `copy`, `state` (as above) |

The backup reads `/persist/anima-sharing/people.json` itself. The sharing broker replaces that file as a whole, so the copy is of one moment, and no second file holds the keys. The path is beside the files of the copy, so `files`, `restore COPY server`, the restore of one file and the monthly test on the drive never reach it; the test reads it in the memory only. Only the restore of a whole folder says that a folder came from an earlier one, never its name or a single file; this is so on the earlier server itself too. With more than one, the newest that is not in Removed counts. A copy without people gives `bad_request` ("This copy holds no people of shared folders."), and all other restores of it work as before. A server that has people already gives `needs_person`. The keys go to the sharing broker on standard input, never in an argument, the environment, a file or a log.

A page restores the folders first and then the people, because a folder that comes later gives nobody access by itself. Directly before the restore of the people it shows the reply of `people COPY`: the name of each person, each right, and the name of the folder here that the right is for, also when that is another name than on the earlier server. A folder that did not come back is shown as one that the person cannot open. The restore starts only from this view. It must say: "Their passwords stay the same. Sharing stays off until you choose the home network on this server." If a person chose it here before, sharing starts at once, and the page says that instead. When nobody has a folder here that can be shared, nothing starts, and the page says so. With `present` above 0 it offers no restore and says that this server has people already.

## Local console action history

The privileged Rust console session records recent local management actions
under the operating-system account that authenticated the session. The
installed sudo entry point supplies the caller UID, and the session
resolves its account name locally. Direct root sessions use the root
account. The shared RDP and VNC console uses the same local account for
these actions.

The history covers changes to Wi-Fi, private remote access, maintenance,
power, updates, enrollment, saved display orientation, shared folders and
bringing files over. A root-owned
ledger under `/persist/anima-console-activity` keeps the latest 50 receipts
across restarts. Each receipt includes a fixed action, account, time and
outcome. The session tries to save a receipt before calling the operation,
then updates that receipt with the reported result. An interrupted request
can retain an unavailable outcome. An accepted reboot request means the
power owner accepted dispatch. Activity reports unavailable or incomplete
history if recording fails, while ordinary maintenance and recovery remain
available. An action name that this version does not know stays in the
history as "An action of another version"; versions before this rule cannot
read a history that has such a name, for example after a rollback.

The authenticated `activity` reply includes the projected records
alongside service transitions and build receipts. Request arguments,
credentials, command output and terminal content are outside this
projection. The console clears Activity when it locks.

## Local remote-access observations

The authenticated `remote-access-status` reply keeps the saved access
choice and listener flag for SSH, RDP and VNC. Each protocol also reports
`localCheck` as `unavailable`, `no-reply`, `unexpected` or `responding`.
The Rust session checks the three fixed IPv4 loopback ports concurrently,
with a two-second budget per protocol. It checks the SSH banner, RDP's
selection of a TLS security mode and VNC's X509Plain offer. These checks
send no credentials. A passing observation applies only to the local
protocol exchange. The device's private route, trust and login are
verified by opening a session from an Anima app. Check again reads a
fresh observation while keeping the saved access choices.

## Installed console telemetry

The unprivileged `anima-osd` service publishes the current observations
approximately every five seconds when the appliance enables its
`--console-snapshot` option. This runs independently of the display and the
private diagnostic socket. The file is replaced atomically in
`/run/anima-observation`, which uses mode 0750. The version 1 JSON frame
uses mode 0640 and is at most 16 KiB. The installed console account may
read it. Only the service account may write to the directory.

The frame contains CPU utilization over the sample interval, memory
total and used bytes, uptime, system battery readings and aggregate
established graphical TCP connection counts. Missing fields are null.
The first valid CPU sample collects a baseline. Graphical counts contain
no connection identities or authentication claims.

The Qt bridge reads a fixed regular file without following symlinks. It
treats a missing, malformed, oversized, future-dated or more than
15-second-old snapshot as unavailable. The console clears expired
values, battery badges and connection counts. It keeps no telemetry
history. The live installer retains its separate battery observation.
