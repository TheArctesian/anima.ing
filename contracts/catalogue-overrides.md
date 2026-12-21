# Catalogue overrides

| Item | Value |
| --- | --- |
| Contract | K1 and K10 under CON-001 |
| Version | 1.1 |
| Date | 2026-12-20 |
| Ruling | R-NEW-gpurevision (H305), [R-856](../docs/rulings.md#r-new-h75overridecontract--catalogue-port-and-environment-overrides) |
| Status | Approved for disposable implementation. Each shipped recipe and machine profile needs independent evidence and review before enablement. |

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
