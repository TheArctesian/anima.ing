# Code device lease contract (TH133)

The operator approved this contract under CON-001 on 2026-12-05 (America/Los_Angeles).
The first-hand answer was “Approve the proposed contract” (R-749). The contract
owners are [K1](../../../contracts/schema.graphql),
[K10 Section 6.6](../../../contracts/work-route.md#66-device-lease-work-th133), and
[K4 Section 13](../../../contracts/tunnel.md#13-device-lease-screen-th133).
This record applies the device lease decisions in R-439, R-640, R-649, R-722, R-724,
and R-727 of [rulings.md](../../rulings.md). The mobile-tool inventory is in
[K8 Section 10](../../../contracts/daemon-push.md#10-proposed-amendment-installed-mobile-tools-th135).

## K1 lease operations

The query `deviceLeases` lists leases held by the caller’s token. Login or browser
authentication with ownership of the account may also list leases of the account’s tokens.
All lease and node IDs are UUIDs. Each item returns `id: ID!`, `generation: Int!`, `platform: DeviceLeasePlatform!`,
`kind: DeviceLeaseKind!`, `stage: DeviceLeaseStage!`, `nodeId: ID`, `displayName: String`,
`estimateSeconds: Int`, `endsAt: DateTime` and `attention: DeviceLeaseAttention`. The operator’s
account view also presents holder token ID, kind and display name. The API carries no token
value or runnable platform identifier. Stages are `REQUESTED`, `QUEUED`, `DOWNLOADING`,
`RECLAIMING`, `PROVISIONING`, `BOOTING`, `READY`, `RELEASING` and `ENDED`.
Attention is `WAITING_FOR_CONFIRMATION` or `NEEDS_ATTENTION` with a stable reason.

- `requestDeviceLease(input: RequestDeviceLeaseInput!): DeviceLease!` accepts a caller-provided
  request UUID, platform and kind, optional runtime and device-type IDs from the reported inventory,
  and an optional enrolled test-phone reference. The hub scopes those fields to the caller and
  reports `VALIDATION` for an incompatible combination. The same token and request UUID with
  identical parameters returns the original outcome. Reuse with different parameters is `CONFLICT`.
- `renewDeviceLease(id: ID!, generation: Int!): DeviceLease!` extends the latest eligible
  expiry by 15 minutes up to the approved maximum age. An atomic check against the hub clock
  happens before renewal. Release, opening a stream, and device input use the same live lease
  and generation test.
- `releaseDeviceLease(id: ID!, generation: Int!): DeviceLease!` stores the end and fences
  operator and holder input before scheduling reclaim. Repeated release reports the original
  accepted end for the same holder and generation. It does not allocate a new device.
- `deviceLeaseChanged(id: ID!)` emits the authorized current item on stage or attention
  changes. A client may reread the lease after reconnect. Server-side expiry and reclaim run
  without a subscriber.
- `openDeviceLeaseScreen(id: ID!, generation: Int!): SessionTicket!` issues the K4
  single-use ticket. Only a ready lease qualifies. An authorized account operator uses the
  same fencing as the holder. After successful phone reclaim, the account operator can read
  `deviceLeasePhoneCleanupReceipt(id: ID!, generation: Int!)` and confirm it with
  `confirmDeviceLeasePhoneCleanup(id: ID!, generation: Int!, receiptId: ID)`. Confirmation
  requires login or browser authentication and the exact receipt ID. The schema leaves the
  ID optional for older clients. A missing or mismatched ID is refused. The receipt covers
  only apps and files introduced by that lease generation.

Holder identity is the authenticating hub token. An API key can hold a lease only when it is
write-scoped and has the `DEVICE_LEASE` permission. Only login or browser authentication may
grant that permission. The permission is off by default. An API key without the permission
receives `FORBIDDEN` before any work is scheduled. A foreign lease has the same response as an unknown lease. Old generations
return `CONFLICT` for the holder. A terminal lease cannot return to ready. Accounts never
receive another account’s screen, input, or token identity.

## K10 work items

The existing claim’s `types` may include `device_prepare` and `device_reclaim`. An inventory
report alone never implies those capabilities. The hub dispatches these work types only to
eligible daemons advertising the exact type, with an authenticated device belonging to the
same account. Work stays on the existing K10 queue, with a ten-minute wait and a reason if
no worker fits. It does not consume a build slot or give the account a compute lease.

`device_prepare` parameters are `{ lease, generation, platform, kind, spec }`. `lease` is the
lease UUID, `generation` the positive fencing integer, and `spec` a fixed union of an iOS
simulator runtime/type, Android emulator image/type, or enrolled test-phone reference.
The daemon makes and stores a local device mapping under the approved prefix using the
same lease generation before booting it. `device_reclaim` parameters are only
`{ lease, generation }`, resolved through that mapping. Neither message accepts a command,
arguments, paths or a direct tool selector.

Progress reports identify the existing K10 item and attempt and the device lease/generation.
They give the stage and optional estimate in seconds. Terminal reports are `ready`, `failed`,
`clean` for simulator or emulator reclaim, and `phone_clean` for a test phone. They carry stable
failure reasons where applicable and omit executable output and raw commands. The work key `(lease, generation, type)` prevents duplicate
provisioning or reclaim after answer loss.
An older daemon declines unknown work and the scheduler never hands it a lease item.
Wrong generation or attempt can never publish ready or clean. Failed reclaim leaves the
device ineligible. On restart a half-made registered device is resumed or removed before
it can be offered again. A phone stays ineligible until the separately authorized cleanup
confirmation. There is no device-wide reset.

## K4 screen and input

Add a lease-bound stream at `/device-screen` on the hub’s existing access listener. The ticket binds the
operator account, authenticated token identity, lease, generation, enrolled node, scope and
client address. Reuse K4’s 30-second single-use ticket rules, including hash-only storage and
wrong-path refusal. The hub refuses invalid tickets before upgrade and closes open streams
on end or an older generation. The node fences locally before accepting input or reclaim.

The data plane carries H.264 AVCC frames on the stream and bounded typed touch, swipe, key
and button messages. Each frame identifies its observation and generation and carries a
frame number, dimensions and orientation. The receiver uses the latest valid display
metadata. An observation ends when the generation or display changes, or at 30 seconds.
Only a frame at most two seconds old qualifies for input. The hub and node both enforce the
generation and frame window. An operation ID is bound to the token, lease and generation.
The first result is retained for a bounded time. A retry returns that result if the request
matches exactly and returns conflict for changed arguments. No key, button or touch state
survives an operation. Waiting for a changed or stable region always ends within 25 seconds,
returns a new screenshot observation on success, and cancels at lease end.

The operator’s sign-in request is the only temporary exclusive input period. It expires
after five minutes and allows one active request. The operator uses a masked field. Its
value is sent once as key events and lives only in memory for that delivery. Screen and
wait streams show a placeholder throughout. The holder can see the fixed reason and
app name and cannot supply input until the request closes. The panel’s current action comes
from fixed templates. It carries no raw key data, credentials or typed value.

## Test-phone enrollment and return

R-NEW-testphoneenrolment approves this amendment to K1 and K10. It covers TH148 and TH149.
TH145 still owns the security review for phone input.

- On the enrolled machine, the operator explicitly selects one connected, unlocked and trusted
  test phone. The authenticated node reports one opaque selection reference, the platform and the
  allowed expiry. The reference expires after 90 seconds and is valid only for that node and
  account. It identifies neither an OS serial number nor a command. The hub has no endpoint that
  lists these selections. The node keeps the local mapping and rechecks the selected device before
  admission and when it performs work. An unknown, expired or foreign reference is unavailable.
- A write-scoped login or browser token enrolls the selection on the owning account after an
  explicit confirmation. An exact retry with the same request ID returns the first result. A
  changed request with that ID is a conflict. The operator may list enrolled phones and remove one.
  Removal blocks new leases immediately and ends an active scoped lease so its reclaim can finish.
  It retains the local resource mapping until affected leases are safely reclaimed.
- A phone reclaim carries a versioned itemized report with a stable receipt UUID, the K10 work
  identity, and the exact lease and generation. The worker returns only apps and files introduced
  by that generation. It derives the report from its saved scope of changes and verifies each
  removal. File labels are bounded relative names. The report carries no file contents, absolute
  paths, secrets or unregistered device identity. An empty complete report is valid when the worker
  established that the lease introduced nothing.
- An exact retry preserves the accepted receipt. A changed receipt for the same work is a conflict.
  A missing, partial or failed report keeps the phone unavailable. The operator can inspect the
  exact receipt before independently confirming its UUID. Existing workers can still return a
  plain clean completion for owned simulators and emulators. A plain clean completion cannot
  make a test phone eligible for confirmation.

### Local Android test-phone selection (TH148)

From the enrolled daemon's login account on Linux or macOS, start Android SDK Platform
Tools' ADB server on a filesystem Unix socket called `android-adb.sock` in the existing
private daemon state folder. The operator can use `adb -L "localfilesystem:<daemon-state-folder>/android-adb.sock" nodaemon server`
in a separate terminal. The exact state folder is `ANIMA_DAEMON_HOME` when configured.
Use a dedicated test phone with no personal accounts or data, connect it by USB, enable
USB debugging, authorize this host on the phone, and unlock it.

Run `anima-daemon select-android-test-phone` in a terminal under the same account and
enter the phone's hardware serial at the hidden prompt. Keep this terminal open and
run the printed `anima device test-phone enroll` command with the owning account's
login in a separate terminal. The printed selection expires after 90 seconds. The
daemon requires the same transport and a fresh positive lock and authentication check
when the hub asks. A missing private ADB socket, multiple USB devices without explicit
transport metadata, and an unsupported or ambiguous lock result make selection unavailable.

Installed acceptance for TH148 uses a disposable Android test phone on a test hub.
Verify one offer at a time, a successful operator-confirmed enrollment, stable opaque
identity for the same phone on the same enrolled node, and refusal when the phone
locks, disconnects, or loses USB debugging authorization before confirmation.
Confirm the raw serial is absent from the hub request and the enrollment list.

## Qualification

Test previous clients and daemons against the new hub, exact retry and lost acknowledgments,
lease expiry before a sweep, a renew that races reclaim, a duplicate ready report, a stale
frame after rotation, release during sign-in and a phone still awaiting confirmation.
Use disposable simulated devices first. TH145 reviews the screen, input, takeover and
credential boundaries. Agent-callable input remains gated on the review required by R-439.
