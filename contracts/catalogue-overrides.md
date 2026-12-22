# Catalogue overrides

| Item | Value |
| --- | --- |
| Contract | K1 and K10 under CON-001 |
| Version | 1.1 and 2 are in force. Version 2 adds volume places and keeps each rule of version 1.1: [Version 2: volume places](#version-2-volume-places) |
| Date | 2026-12-20. Version 2: 2026-12-22 |
| Ruling | R-922 (H305), [R-856](../docs/rulings.md#r-new-h75overridecontract--catalogue-port-and-environment-overrides). Version 2: R-NEW-placestext (operator, 2026-12-22, CON-001) |
| Status | Approved for disposable implementation. Each shipped recipe and machine profile needs independent evidence and review before enablement. Version 2 is accepted; nothing of it is enabled before the tests of the Docker facts of task H327 c pass on a real engine. |

## Recipe, plan and receipt

The shipped recipe revision covers its manifest, Compose file and environment
template. Version 1.1 appends each GPU form in CUDA then ROCm order. For each
present form, hash its file name (`compose.cuda.yaml` or `compose.rocm.yaml`)
and its full text as two more length-prefixed parts in the same digest.
A recipe without a GPU form keeps its revision. A change to any form requires
a new review of overrides for this recipe.

The manifest may declare an existing port's exact service, target,
default published port and permitted range. Version 1 admits an unchanged
TCP/127.0.0.1 bind and a single published number at each declared field.
All published ports must fit 1024–65535, exclude Anima's reserved ports and
be unique. A port-based smoke probe uses the same effective host port.
The ordinary runtime health observation still uses the existing waiter.

An environment slot declares its exact template variable and service
environment field. The accepted values are Boolean, bounded integer or a
finite choice ID. Both the default and each choice have a closed serializer.
The variable must occur only at the declared environment value, must have
its reviewed default and must be absent from the generated-variable list.
The recipe compiler applies only those structured changes. Re-run the
portable Compose and Catalogue checks, verify that the remaining parsed
structure is identical and preserve the pinned images and all reviewed
topology, network and health settings. External secret references, arbitrary
values and environment text require a separate approved contract.

The approved first scope is for a **new volume-free installation**.
Refuse volume-bearing recipes, binds and unresolved or implicit volume use
where fresh attachment ownership cannot be proved. No volume slot or choice
is accepted. A clean read and a successful Docker volume-create response
alone cannot prove ownership through attachment. Existing default installs
continue under H60/H65/H74.

The proposal contains an exact shipped entry ID and recipe revision, a
device ID and one to sixteen explicitly changed slots. Reject duplicates,
unknown slots, wrong types, invalid choices and requests equivalent to
defaults. Normalized metadata is limited to 4 KiB. The complete effective
typed choices are ordered by ASCII slot ID. The plan digest is lowercase
SHA-256 over RFC 8785 canonical JSON containing exactly `version` (1),
`entryId`, `recipeRevision`, `deviceId`, `deviceRevision`, `changes`,
`effective`, and `imageDigests`. UUIDs are canonical, values tagged with
the K1 kind, digests ordered by ASCII digest, and labels and display text
omitted. Preview is a Hub read with zero machine or provider requests.

The dedicated write-key grant `CATALOGUE_OVERRIDE_REQUEST` permits preview,
inert preparation and reads of that credential's receipt. Only a Login
or authorized browser may mint this grant. An existing authorized Login
or linked operator CLI and a browser may prepare under their own identity.
Ordinary keys keep the existing advisory Catalogue plan. Prepare recomputes
the digest against the current recipe and device revision, then allocates
a fresh application UUID without creating machine resources. A random
UUID idempotency key is scoped to tenant and authenticated requester.
The same canonical proposal returns the original request. A different
proposal with that idempotency key conflicts. This immutable request
expires in ten minutes if unapproved and points to
`/hosting/catalogue/overrides/<request UUID>`. An edit needs a new request.

An authorized same-tenant self-hosted browser reviewer with a current
same-origin write session may explicitly request admission for the exact
request ID and revision. A read or status poll creates no work. Hosted
review remains blocked. Only the browser review exposes specific fixed
collision and policy reasons. The authorized requester sees bounded
status, job ID and health. Probe refusal and unavailable admission are
redacted to unavailable and machine-specific failures project as apply
failed. Exclude files, generated values, other resource or owner identities,
machine probe internals and raw logs from all new public reads and errors.
Generic job and audit reads omit private override work. The recorded
approval and lifecycle audit remain part of the Hub's durable chain.

## Admission, approval and worker recheck

The K10 work types are `application_admission` and
`catalogue_override_apply`, kind `host`. Each requires the current K8
credential and K10 device signing, exact device/holder/attempt and current
local applications-program support. The Hub accepts an admission check
only after a matching device advertised both types and management within
the past 30 seconds. No fallback to `application_apply` or reinterpretation
of any old work type is permitted. An unsupported system may show the
plan and return unavailable for admission. An ordinary work read or log
reader gains no access to probe data or private job parameters.
The approved apply reserves a fresh application binding and stamps the
job with its exact installation lifetime in the enqueue transaction.
Claim, one-use file release and active authorization require that same
generation. The terminal installation update uses the same generation.
This does not grant access to any operator or agent history root.

Use one in-flight admission per tenant/device, three enqueues per request,
ten per tenant in a rolling minute and ten seconds between settled checks
for the same request. Repeating an outstanding check returns its ID. The
canonical work parameters are at most 2 KiB. The job must be claimed within
20 seconds of enqueue. The device has eight seconds from receipt to finish
and the Hub expires the attempt 12 seconds after claim. There is no second
attempt. A new settled refusal or timeout clears eligibility from a prior
pass. The probe reserves no socket or engine resource and performs no
remote lookup or external call.

A supported machine is a reviewed rootful Linux system Docker profile with
Engine 28 or later, a fixed authenticated local Unix endpoint, and the
applications program and engine in the host network namespace. Require
known IPv4 bridge filter/NAT policy, disabled direct routing and no
unverified forwarding, proxy or alternate namespace. An engine version
alone establishes no policy. Observe all effective TCP/127.0.0.1 tuples
including defaults, against complete Docker allocations and local TCP
sockets, including wildcard, dual-stack, stopped or ambiguous allocations
that affect the result. Read exact absence of the new application record
and its UUID-derived project. Recheck management, device policy, grants,
lease and capacity. Return a fixed refusal when completeness or unchanged
settings, boot, engine and policy generations cannot be proved.

The admission payload carries version, request ID and revision, plan
digest, application ID and ordered port tuples with service, target port
and published port. No environment or volume value is sent. A passing
`done` report adds one CSPRNG-generated admission ID to the same binding
under `result.admission`. The Hub accepts only that paired holder and
attempt. Earlier states omit the member. A byte-identical final-report
retry on the same currently authorized holder/attempt returns the same
acknowledgement without extending a deadline. Superseded or changed
final reports are rejected.

The locally authenticated applications program stores one unspent check
in memory for the exact request/revision, application, full port
projection, device and local generation. It expires 60 seconds after the
monotonic start of the probe. The Hub expires it at the earlier of the
request and credential deadlines and 45 seconds after Hub claim. Restart,
grant change or a superseding authorized check invalidates the local
proof. Deny a new check while an admitted apply holds that local work slot.

Before enqueueing apply, repeat existing H65 same-origin and operator
checks, and lock the factor account, requester, request, review browser
and exact device. Resample Hub time under the locks. Revalidate current
credential scope and absolute/idle deadlines, exact immutable request and
recipe/device revisions, and a passing fresh unconsumed attempt. Check
fresh unused TOTP and claim its step, consume the stored proof, record the
exact job and durable audit together. Rollback leaves no job and releases
the factor step, while failed-code throttling remains independent. A
matching authenticated replay returns that receipt without repeating work.

Apply carries the exact request/revision, SHA-256 plan digest, application
and admission IDs, approved Compose/environment hashes, and the ordinary
recipe-derived pull and keep values. Each existing sealed file purpose is
one-use for the exact holder, device and attempt. Before claim, recheck
placement, the grant, account and recipe revocation, and the deadline.
After claim, use the existing stop and file-refusal paths for revocation.
Before any mutation, the local applications program verifies the one
unspent generation-bound proof, file hashes, final form and exact admitted
projection under existing managed-work serialization. Repeat current
policy, project ownership and port checks immediately before resource
creation and workload start. Consume the proof once. The existing safe
execution lease applies after that consumption, bounded at 1,800 seconds.

The apply never retries an unknown boundary by scheduling a second
application. Keep durable exact attempt ownership, reconcile an
ambiguous effect by exact engine IDs or report outcome unconfirmed.
Engine refusal after a new port collision is the observed result.
Only confirmed attempt-owned resources may be cleaned. Keep job state,
fixed cause and observed runtime health separate. Health has healthy,
unhealthy, no check and unknown states. Each generic report uses the
existing bounded envelope and fixed codes only.

## Database custody

K2 migration 0041 extends the existing write-key allowlist. Migrations 1127
and 1128 hold the immutable requests, one-use proofs, original approval
deadlines and exact final report acknowledgements. The only jobs constraint
change adds the two H75 shapes. Keep file custody in the existing sealed
application file table. Only the H75 claim, report, file-release and review
transactions join these private rows to the matching job, current requester
and device revision. Those reads use the exact IDs for the selected action.
Each attempt and probe keeps its own receipt. Generic work views receive
ordinary job state without the probe proof or sealed file metadata.

## Clients

CLI Catalogue plan/apply and MCP Catalogue plan/apply send the same typed
proposal and expose the same authorized readback. MCP preparation follows
the normal change policy. A separately signed-in browser owns admission
and approval. Keep the exact target, effective settings, dated admission,
queue receipt and runtime result independently legible in the existing
Hosting shell. CLI and MCP never accept browser approval or TOTP.

## Version 2: volume places

Accepted by R-NEW-placestext (operator, 2026-12-22, CON-001; H327 a). It is the text of Section 5.2 of
[hosting-storage-places.md](../docs/proposals/hosting-storage-places.md) (HOST-074). Item 1 of
[R-816](../docs/rulings.md#r-816--reviewed-hosting-changes-and-local-model-controls) permits typed
named-volume overrides "where the recipe allows them"; this is their form. A reviewer separate from
its writer reads it, and then the operator rules on it (CON-001). Version 1 stays in force until
that ruling. Each rule of version 1 that this section does not change stays. The rules at the
machine are in K10 ([work-route.md](work-route.md)), Sections 4, 6.4.2, 6.4.5, 6.4.6 and 6.4.8,
with the same mark. The K1 text is [h327-k1.graphql](proposed/h327-k1.graphql).

### The slot kind `VOLUME_PLACE`

- The manifest can declare a slot of the kind `VOLUME_PLACE` for one object of `anima.volumes` of
  the recipe that has `place` true or `media` `all`. The slot names that volume, its kind of copy
  and whether it is the media volume, as `anima.volumes` gives them. A volume has at most one slot.
- The default of each slot is `default`: the volume stays on the disk of the engine, as today.
- A value is one of these texts: `default`; the name of a storage place that the newest claim of
  the device reports with `state` `ok` (K10 Section 4); or, for the media volume only, `media`, when
  that claim reports the media place with `state` `ok`. A media volume takes no name of a storage
  place. A value is never a path.
- The serializer of a value is its text. In the plan digest the value has the K1 kind
  `VOLUME_PLACE`.

### Which recipes version 2 admits

Version 1 refuses each recipe that has a volume. Docker gives a volume no identifier but its name,
and Compose uses a volume of that name that exists. Thus a clean read and a successful create cannot
prove that a fresh volume belongs to the new installation (OD-HOST-104).

Version 2 admits a recipe with volumes only when each top-level volume of its Compose file has a
`VOLUME_PLACE` slot. A plan for such a recipe must change each of those slots from `default`: to a
storage place, or, for the media volume, to `media`. A plan that leaves a volume at `default` is
refused: that volume would be a plain named volume on the disk of the engine. A plan changes at most
16 slots in all, so a plan whose volume slots and other changed slots are more than 16 together
cannot be admitted.

For such a recipe, version 2 changes four sentences of version 1:

- "a new volume-free installation" becomes "a new installation whose volumes each have a place";
- "Refuse volume-bearing recipes" becomes "Refuse a recipe with a volume that has no
  `VOLUME_PLACE` slot, and a plan that leaves such a slot at `default`";
- "No volume slot or choice is accepted" becomes "No volume slot or choice is accepted other than
  `VOLUME_PLACE`";
- "No environment or volume value is sent" stays true for each value apart from the member
  `storage` (Admission and apply, below).

Each other sentence of version 1 about volumes stays.

### The proof of a volume in a storage place

A volume in a storage place is proved by its folder, not by the Docker volume. The worker proves it
in these steps, in this order. A step that fails stops the apply before a container starts.

1. Prepare allocates a fresh application UUID (version 1). The folder of each volume holds that
   UUID: `<place>/<application>/volumes/<volume>`.
2. The probe, and the worker again directly before it creates a resource, open `<place>/<application>`
   from the checked place with no link and find it absent. Else the probe refuses, and the worker
   ends the apply with `name_taken`.
3. The worker writes `storage.json` with the state `first`, and then makes `<place>/<application>`,
   `volumes/`, `copies/` and `volumes/<volume>` itself, with `mkdirat` from the opened parent, as the
   user that it runs as, with the mode `0700` that it sets itself. It records the inode of each in
   `storage.json` (K10 Sections 6.4.5 and 6.4.6). Only the identifier 0, an administrator account and
   that user can write the place and each folder above it (K10 Section 6.4.2, rules 4 to 6).
4. The final form gives the volume the driver `local` and exactly the options `type` `none`, `o`
   `bind` and `device`, the real path of that folder.
5. After `up --no-start` and before any start, the worker reads the volume of that name from the
   engine. The driver must be `local`. The option map must be exactly those three options, with the
   same `device` and no other option. Else the apply ends with `name_taken`: a volume of that name was
   there before.
6. The worker then opens `volumes/<volume>` from its checked parent with no link, and finds a folder
   with the recorded inode and the mount identifier of its place.

When each step passes, a container of the installation that attaches the volume by its name gets
the folder of step 3. This is true for each Docker volume that can hold that name: a local volume
with these options mounts its `device` folder and nothing else. The worker never gives `--yes` to
Compose, it gives Compose `/dev/null` as stdin, and the final form never has `x-disposable`, so
Compose does not make the volume again with a different definition. After the check, the worker
starts the containers with the Compose command `start`, which makes no volume.

The proof, and the protection of a boot with a disk that is not mounted, rest on the Docker facts
that the design names D1, D3, D4 and D5 (its Section 13). Task H327 c tries each on a real engine,
with these points that the design does not name:

- D3: the engine removes the folder `_data` of the volume only after it unmounts it, so the removal
  of the volume deletes no file of `volumes/<volume>`.
- D4: Compose, with `/dev/null` as stdin and no `--yes`, does not answer its question "Recreate (data
  will be lost)?" and keeps a volume whose definition differs, with no error. The options that
  `docker volume inspect` gives and the options that the driver mounts are the same.
- D5: a boot with the disk of a place not mounted starts no container that mounts a placed volume
  or the media place, also after a restart of the engine. The test also records what the engine does
  when the disk comes later.

`type: none` with `o: bind` is not in the documentation of Docker, so the tests run again for each
new major version of the engine. Until each of D1, D3, D4 and D5 passes on the supported machine
profile, no recipe with a `VOLUME_PLACE` slot is enabled, and the applications program refuses an
item that names a place (K10 Section 6.4.4).

The media volume needs no proof of attachment. The final form makes each of its mounts a bind of
`<media place>/data`, not a Docker volume, with `bind.create_host_path` false (K10 Section 6.4.4).
Its data is shared on purpose, and the plan says so.

A volume on the disk of the engine still has no proof. It waits for OD-HOST-104 of
[hosted-applications-plan.md](../docs/plans/hosted-applications-plan.md) and for its own contract
text (task H250).

### Plan, digest and device revision

- The plan names the place of each volume. For the media place it says: "Shares the media place. The
  application can read, change and delete each file of the media place." For a read-only mount:
  "Shares the media place. The application can read each file of the media place."
- A plan with a `VOLUME_PLACE` change has `version` 2 in its canonical JSON. Each other plan keeps
  `version` 1 and the digest of version 1.
- `deviceRevision` stays as in version 1. The canonical JSON of version 2 contains exactly the
  members of version 1, with `version` 2, and two more:
  - `storagePlaces`: a list with one object `{ "name": <text>, "state": "ok" | "missing" }` for each
    object of the member `storagePlaces` of the claim that the plan read (K10 Section 4), the media
    place with the name `media`, in ASCII order of `name`. An empty list when that claim has no
    place.
  - `mediaOwner`: `{ "user": <whole number>, "group": <whole number> }`, the `owner` of the media
    place in that claim, when the plan puts the media volume in the media place; else `null`.

  The digest is the same SHA-256 over the RFC 8785 canonical JSON, so a second hub that reads the
  same claim computes the same digest. It does not bind `freeBytes`, `totalBytes` or `network`, so
  that a change of free space does not make each plan stale. A change of a name, a state or the owner
  makes the person prepare the plan again.
- Preview, prepare and the approval each read the newest claim of the device of the last 30 seconds
  whose `applications` is `on` (K10 Section 4). With no such claim the plan has no place: preview and
  prepare refuse a `VOLUME_PLACE` value that is not `default`, and the approval of a plan with a
  `VOLUME_PLACE` change is refused as stale, as for a changed device revision in version 1.
- A name that the administrator removes and sets again for a different folder, while no application
  uses it, keeps its name and its state. The digest does not see that change. The plan names a
  place, and the probe and the worker check that place at the machine.
- The plan shows the free bytes of each place that it names, from the same claim, as display text.
  The digest omits them.
- When the plan puts the media volume in the media place, the compiler sets the two variables that
  `anima.mediaOwner` of the recipe names to the `user` and the `group` of the `owner` of the media
  place (OD-HOST-130 B). They are not slots, and the plan shows the owner. Each other part of the
  Compose file and of the environment template stays as the recipe has it: the place goes in the
  member `storage` of the items, not in the file.
- A preview is still a hub read with no request to a machine. It reads the newest claim that the hub
  holds.

### Admission and apply

- The admission payload adds the member `storage` of K10 Section 6.4.6: for each volume its place and
  its kind, or `{ "media": "all" }`. Version 1 says "No environment or volume value is sent". In
  version 2 this stays true for each value apart from `storage`. The canonical work parameters stay
  at most 2 KiB.
- The probe also checks each storage place of `storage`: it is set at the machine, it passes the rules
  of K10 Section 6.4.2, and `<place>/<application>` is absent. For `{ "media": "all" }` it checks that
  the media place is set, passes its rules and has the owner that the plan binds. The probe makes no
  folder. A probe that fails gives a fixed refusal, which only the browser review shows by name, as in
  version 1. The fixed codes are `storage_place_missing` (a place is not set, breaks a rule, or has a
  different owner) and `storage_folder_exists` (`<place>/<application>` exists).
- The local proof of the applications program also binds the exact member `storage`.
- `catalogue_override_apply` carries `storage`, the same as the admission payload. Before it creates a
  resource, the worker repeats the checks of the probe. It then follows the steps of the proof above
  and the rules of K10 Section 6.4.6, and records the places in `storage.json`. A first apply that
  fails before its start leaves no folder in a place (K10 Section 6.4.6): these are the confirmed
  attempt-owned resources of version 1 that the worker cleans. A `catalogue_override_apply` with
  places that fails leaves the application bound to the machine with its places (K10 Section
  6.4.8), so that K1 `queueApplicationRemove` with `volumes` true can clear what the attempt left.
- The worker reports the K10 cause `place_missing` with the fixed code `storage_place_missing`, and
  `name_taken` of a place (its folder exists, or a volume of the name was there before) with the
  fixed code `storage_name_taken`. Each other cause keeps its code of version 1.
- The hub maps each of these three codes to the K1 value of the same name in capital letters
  (`STORAGE_PLACE_MISSING`, `STORAGE_FOLDER_EXISTS`, `STORAGE_NAME_TAKEN`), and each other code as in
  version 1.
- The hub records the places with the receipt. Each later `application_apply` of that application
  carries them (K10 Section 6.4.6). "No fallback to `application_apply`" stays: the first places come
  only from `catalogue_override_apply`.
- K2 records the places with the receipt. The canonical JSON of the plan binds their names and
  states (above). No new table is needed.

### Who can choose a place

- Each other rule of version 1 stays: the grant `CATALOGUE_OVERRIDE_REQUEST`, the review in a separate
  signed-in browser with a fresh TOTP code, one use, and the refusal of a key or a tool that approves.
- An API key or an MCP tool that installs with no override gets the defaults: each volume on the disk
  of the engine (K10 Section 6.4.12).
- A hosted hub offers no `VOLUME_PLACE` slot while the hosted review stays blocked. A machine of a
  hosted hub can set places, but the plan does not offer them.
- The supported machine stays the reviewed rootful Linux system Docker profile of version 1. K10
  Section 6.4.2 refuses a place on an engine of a user and on a host with SELinux enforcing.
- The command line takes the value as `--set <volume>=<place>`, for example
  `anima catalogue plan <entry> --device <device> --set library=hdd`. The MCP plan tool takes the same
  value. Neither shows a path.

### What version 2 still refuses

- A volume that a plan leaves on the disk of the engine (`default`), and each recipe with a top-level
  volume that has no `VOLUME_PLACE` slot. Both wait for OD-HOST-104.
- A mount of a `binds/<name>`.
- A volume that the Compose file does not name: an anonymous volume of an image, or each other
  implicit or unresolved use of a volume.
- The choice of an existing volume or an existing folder (R-833).
- A place for an application that exists. An override is for a new installation only. A change of the
  place after the install is not in this version (OD-HOST-131 A).
- A value that names a path, a device or a mount point. A mount of a part of `data` of the media place
  (`volume.subpath`).
- A place on a hosted hub while its review stays blocked.
- External secret references, arbitrary values and environment text, as in version 1.
