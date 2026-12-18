# Record: the self-hosted pairing transaction and key custody (task A2ae)

| Item | Value |
| --- | --- |
| Document | The review of task A2ae of [projects-and-builds-plan.md](../../plans/projects-and-builds-plan.md#hosting-builds-and-staging-handoff) |
| Version | 1.0 |
| Date | 2026-12-18 |
| Status | Proposed. No contract changed. Each contract point is a recommendation that waits for a ruling (CON-001). It holds task A2af until the decisions of Section 10. |
| Rulings | R-890 and R-906 (OD-W62); R-907 still holds the unsafe read |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Kind | Record. It adds no requirement (PLN-010). |

## 1. Question and limits

Which transaction pairs the owner of one machine with one self-hosted Hub, and where is each key kept? R-906
permits opt-in pairing with separate machine administrator and Hub operator sessions, a comparison of fingerprints
and a fresh one-use code. Replacement makes earlier evidence ineligible. R-906 permits no actual enrollment, no
signed build trust and no deployment.

This record gives the transaction, the refusals, the retry rules and the proposed contract text for task A2af. It
uses only the pure check [pairing.rs](../../../crates/daemon-core/src/pairing.rs), the disposable
[owner record](../../../crates/hub/tests/fixtures/owner/pairing.sql), the real Access functions and synthetic keys in
a disposable PostgreSQL. No real key, no enrollment, no grant, no device call and no live Hub was used. No file of
`contracts/` and no migration changed.

Sections 3 to 7 are recommendations, not rulings (PLN-010, CON-001). Where they say "never" or "only", that is the
proposed rule for the open decision that Section 10 names. Task A2af waits for those decisions. The tests of Section 8
exercise a model, not a production store (Section 8 gives the assumptions).

## 2. What exists, and what it does not prove

| Part | Fact |
| --- | --- |
| Pure check (A2m) | `Challenge::matches` needs the same subject, sessions and stored digest, an age of 0 to 299 seconds, a valid predecessor, equal fingerprints on the two sides, and three Ed25519 signatures: the Hub key, the administrator key and the possession of the owner key. The digest is domain-separated (`anima/source-owner/pairing/1`). |
| Lab record (A2g) | One subject row with Hub, device, enrollment, epoch, generation and eligibility. A change from eligible to not eligible rotates the epoch. A decision is also the receipt. An owner key is unique for all time. Readiness is a view that joins the current owner. |
| Access (A2u) | `lock_factor_account`, `lock_hosting_browser` and `fresh_hosting_totp` are the real functions. The code is one-use, the 5-minute elevation is never set, and five wrong codes end the browser token. |
| Not proved | The transport between the machine and the Hub, the place of the owner key, the Hub-signed receipt, the K1 surface, the audit entry, a real enrollment and a real restore. A2af and later tasks own these. |

Two gaps of the lab are design points, not defects of A2g or A2m:

- The recovery read returns a generation only for a current Pair or Replace. It returns nothing for a withdrawal and
  nothing for a superseded receipt. Section 6.2 proposes a receipt with its present state.
- After a withdrawal the subject stays not eligible. The lab has no reopen action: a test sets `eligible` again by
  hand. Section 6.4 proposes an explicit reopen.

## 3. Parties and key custody

| Party | Key or identity | Where it is kept | Who can use it |
| --- | --- | --- | --- |
| Hub operator | Browser token of the kind `browser`, scope `WRITE`, same origin, self-hosted Hub only, and the authenticator | The Hub (Access) | The person in that browser |
| Hub | The Hub key of K10 Section 15.9 | The Hub database, sealed with the key of SEC-004 | The Hub process |
| Machine administrator | A key of one administrator session, made for each pairing | The administrator program, in memory, for at most the life of the challenge | The administrator at the machine |
| Machine owner | The owner key | Outside the home folder of the daemon and outside each work folder (Section 3.1) | The administrator program only |
| Daemon | The device key of K10 Section 15 and the daemon token | The daemon folder | The daemon. It relays public values only. |

### 3.1 Custody (recommended for OD-W-NEW-ownerkey)

The recommendation:

1. The administrator program makes the owner key. The daemon never makes it, never reads it and never signs with it.
2. The private part never goes to the Hub, to the daemon, to a log, to a command line, to a work folder or to a build.
3. The user of the daemon and the user of each build cannot open the key. Proposed places:

   | System | Hardware | Software store, when there is no such hardware |
   | --- | --- | --- |
   | AnimaOS | A TPM 2.0 key that the root execution broker holds | A root-only folder outside `/var/lib/anima-daemon`, mode `0700`, the key file `0600` |
   | Other Linux | A TPM 2.0 key of an administrator | The same root-only folder |
   | macOS | A Secure Enclave key with user presence, in the Keychain of the administrator | The login Keychain of the administrator, not the item of the daemon |
   | Windows | The Microsoft Platform Crypto Provider, for an administrator account | The Software Key Storage Provider of an administrator account |

4. A replaced or withdrawn key is retired at the machine when the Hub receipt arrives. The administrator program
   deletes its private part and keeps its fingerprint in a list of retired keys.
5. The pure check uses Ed25519. K10 Section 15.2 uses ES256 because the Secure Enclave and TPM 2.0 have it. The choice
   is OD-W-NEW-ownerkey.

A person who controls the daemon user can relay a false offer, but cannot sign the possession of the owner key. The
comparison of the owner fingerprint by the person stops a changed offer. A person who controls the Hub can show a false
Hub fingerprint; the comparison of the Hub fingerprint at the machine stops it. A person who controls the
administrator account of the machine controls the owner key. This record does not protect against that.

## 4. The transaction

This section and Sections 5 to 7 are the recommendation for OD-W-NEW-ownercontract.

### 4.1 States

| Object | States |
| --- | --- |
| Owner subject of a device | `unpaired` (generation 0), `paired` (generation n, current), `withdrawn` (generation n, not eligible), `fenced` (not eligible after a loss of certainty; new epoch) |
| Challenge | `prepared`, `consumed` (a receipt exists), `expired` (300 seconds after issue, or the end of either session), `superseded` (the subject changed) |
| Owner key at the machine | `candidate`, `current` (after the receipt), `retired` |

### 4.2 Steps

1. **Offer at the machine.** The administrator runs the administrator program, not as the daemon user. It makes a
   fresh administrator session key and, for Pair and Replace, a fresh owner key. It sends an offer through the daemon:
   the device, the action, the owner public key, the administrator public key and session, and the fingerprint of the
   predecessor that its journal holds. The Hub keeps the offer as waiting. An offer grants nothing.
2. **Prepare in the browser.** The operator opens the device in a same-origin browser. The Hub takes the locks of
   Section 4.3, reads the subject, and writes one challenge: a UUID v7 operation, a 32-byte nonce, the issue time, the
   subject (Hub, device, enrollment, epoch, generation, predecessor), the sessions and the owner key. The page shows the
   Hub fingerprint, the owner fingerprint, the action, the generation and the expiry.
3. **Confirm at the machine.** The administrator program gets the challenge through the daemon. It checks the Hub
   signature with the Hub key that it recorded, the device, the generation (not lower than its journal), the
   predecessor (equal to its current owner key), and that the candidate key is not in its retired list. The
   administrator compares the two fingerprints with the browser page. Then the program signs the administrator
   confirmation and the owner possession. The daemon relays the signatures.
4. **Confirm in the browser.** The operator types the two fingerprints that the machine shows, or confirms that they are
   equal, and a fresh authenticator code. The Hub takes the locks again, reads the time after the wait, runs
   `matches`, refuses retired keys and used operations, claims the code, writes the decision and writes the audit entry. The
   earlier readiness ends because readiness is derived (Section 4.4). All of it is one transaction.
5. **Receipt.** The Hub signs a receipt (Section 4.7). The daemon relays it. The administrator program checks it,
   writes it to its journal, makes the new key current and retires the earlier key.

### 4.3 Lock order (proposed; shared with A2ah and A5f)

Each transaction that changes or reads the owner state for a decision takes the locks in this order. It takes no lock
of a lower step after a lock of a higher step.

1. `access.operators`, the row of the operator, `FOR NO KEY UPDATE` (`lock_factor_account`).
2. `access.api_tokens`, the browser token, `FOR UPDATE` (`lock_hosting_browser`).
3. `devices.devices`, the device row, `FOR UPDATE` (`devices::lock`).
4. The owner subject of the device, `FOR UPDATE` to change it, `FOR SHARE` for a readiness check.
5. The challenge row of the operation, `FOR UPDATE`.
6. The code claim: an `UPDATE` of the operator row of step 1, which the transaction already holds.
7. The decision or withdrawal insert and the subject update.
8. The audit entry last (`events::audit` holds the advisory lock of the chain until the end; LOG-024).

Facts of the code now: the enrollment path takes step 3, then `metrics.daemons`. The Hosting approval takes step 1,
its request row, then step 2 and then step 3. The proposal adds: the enrollment path then calls one `devices` function
that changes the enrollment of the owner subject (step 4); source admission and dispatch in `jobs` take step 3, then
step 4 with `FOR SHARE`. These orders agree. The Hub reads its clock after the last lock wait, as
`a2g_expiry_is_checked_after_waiting_for_the_device_lock` proves for the model.

### 4.4 Generations and epochs (proposed; shared with A2ah and A5f)

- The generation of a subject only rises. Pair and Replace add 1. A withdrawal records the current generation and does
  not add 1. Only a restore of the database can bring an earlier number back (Section 6.4).
- The epoch changes at each loss of certainty: a change to not eligible, a known restore, and a fence by the
  administrator. An epoch never comes back.
- The enrollment identity changes at each enrollment and at each token replacement or revocation. A routine renewal
  keeps it. The proposal is one general column (Section 7.2). It does not reuse
  `daemons.threshold_enrollment_generation` of H125, which has its own meaning.
- Every binding uses the tuple (Hub, device, enrollment, epoch, generation, owner fingerprint). A generation number
  alone is never enough, because a known restore can bring a number back (Section 6.4).
- Readiness is derived. A build attempt is ready only while its tuple equals the current decision, under step 4 of
  Section 4.3, at admission and again at dispatch. Replacement thus retires earlier readiness with no extra write.

### 4.5 Audit records (proposed)

One audit entry for each change, in the transaction of the change, with the actor, the device and these fields only:

| Change | Action | `change` member |
| --- | --- | --- |
| Pair | `Accept` | `ownerAction`, `operation`, `generation`, `ownerKeyId` |
| Replace | `Update` | the same, and `previousKeyId` |
| Withdraw | `Delete` | `ownerAction`, `operation`, `generation`, `ownerKeyId` |
| Fence, revoke or restore | `Deactivate` | `reason` (`enrollment`, `fence`, `restore`, `operator`), `epoch` |
| Reopen | `Activate` | `operation`, `epoch` |

A refusal writes no audit entry. A wrong code writes the failed attempt of Access, as for each Hosting approval.

### 4.6 Redaction (proposed)

Never log, never put in an event, an error or a notification: the nonce, the digest, a signature, the one-use code,
the browser token or its cookie, an administrator session key, or a private key. The process log carries the route
template, `operator_id`, `device_id` and the fixed outcome only. The audit entry carries key identifiers (the
fingerprint), never the public key. The browser shows fingerprints, not keys.

### 4.7 Machine proof (proposed)

- **To the Hub.** The administrator confirmation (`admin-confirm`) and the owner possession (`owner-possession`) sign
  the challenge digest and the two fingerprints that the machine compared. The Hub checks both with the keys of the
  offer. The daemon device key signs the relay request (K10 Section 15.5), so a request with the token alone fails.
- **To the machine.** The Hub signs the receipt with the Hub key: the text `anima/source-owner/receipt/1`, the Hub
  identity, the device, the enrollment, the epoch, the generation, the operation, the action, the owner fingerprint,
  the predecessor fingerprint and the decision time. The machine keeps the newest receipt in its journal. It accepts a
  receipt only for its own pending operation, for the same epoch with the next generation, or for a new epoch after
  the administrator confirms a restore notice (Section 6.4).
- A local builder identity never replaces a Hub attempt. The later Hub commitment binds the operator, the account, the
  forge and repository IDs, the project, the request, the job, the attempt, the enrolled builder (device and
  enrollment) and the owner tuple of Section 4.4. This record does not specify that commitment; task A2ag does.

## 5. Refusal matrix

Each refusal changes nothing and uses no code, except where the table says so. The Hub gives one fixed text for each
row. It does not say which field was different.

| Condition | Where | Code and text (proposed) | Code used? | Retry | Test |
| --- | --- | --- | --- | --- | --- |
| Hosted Hub | Resolver | `FORBIDDEN` "Machine owner pairing is unavailable on a hosted Hub." | No | None | A2af |
| API key, agent, MCP or linked CLI, on the two mutations or `machineOwnerPairing` | Resolver | `FORBIDDEN` "Open the device in a signed-in browser." | No | Use the browser | `a2g_exact_signed_approval_and_current_enrollment_required` (linked CLI) |
| Not same origin | Resolver | `FORBIDDEN` "Submit the pairing from this hub's browser page." | No | Use the page | A2af |
| Other browser or operator | Locks | `NOT_FOUND` "That pairing is unavailable." | No | Prepare again in this browser | `a2g_exact_signed_approval_and_current_enrollment_required` |
| Session ended or changed | Locks | `FORBIDDEN` "Sign in to the browser again before pairing this machine." | No | Prepare again | `a2m_session_changes_and_uncertainty_require_new_reviews` |
| Challenge older than 299 seconds, or past either session | After the lock wait | `CONFLICT` "The pairing changed or expired. Prepare it again." | No | Prepare again | `a2g_expiry_is_checked_after_waiting_for_the_device_lock` |
| Subject changed: enrollment, epoch, generation, predecessor | After the lock wait | The same `CONFLICT` | No | Prepare again | `a2ae_revoke_that_wins_the_device_lock_refuses_the_waiting_replacement` |
| Fenced, withdrawn or not eligible | After the lock wait | The same `CONFLICT` | No | Reopen, then prepare | `a2ae_known_restore_fences_restored_approvals_until_a_fresh_pairing` |
| Wrong signature, wrong role, other authority | `matches` | The same `CONFLICT` | No | Confirm at the machine again | `a2m_requires_two_independent_authorities_and_both_fingerprints` |
| Fingerprints not equal on one side | `matches` | The same `CONFLICT` | No | Compare again, prepare again | `a2m_requires_two_independent_authorities_and_both_fingerprints` |
| Invalid predecessor (missing, Hub key, administrator key) | `matches` | The same `CONFLICT` | No | None | `a2m_rejects_invalid_predecessor_even_with_matching_signatures` |
| Retired owner key, or operation already used | Store | The same `CONFLICT` | No | A new key | `a2ae_known_restore_fences_restored_approvals_until_a_fresh_pairing` |
| Withdrawal by a key that is not current | Store | The same `CONFLICT` | No | None | `a2m_withdrawal_retires_readiness_and_competing_operations` |
| Wrong or used code | Access | `FORBIDDEN` "Enter a fresh, unused authenticator code." | A failed attempt is kept | Next code | `a2ae_lost_reply_reads_one_receipt_and_never_acts_twice` |
| No authenticator | Access | `FORBIDDEN` "Set up an authenticator before pairing this machine." | No | Set it up | A2af |

## 6. Retry and recovery

### 6.1 Concurrent replace

Two decisions for one subject wait on step 1 of Section 4.3, then on step 4. The first commits. The second reads the
new subject after its wait and gets the `CONFLICT`. Its code stays unused when it fails before the claim. Proof:
`a2g_only_one_replacement_survives_racing_source_requests` (two replacements),
`a2ae_a_replacement_that_wins_the_race_refuses_the_queued_withdrawal` and
`a2ae_a_withdrawal_that_wins_the_race_refuses_the_queued_replacement`. The two A2ae tests force the order: the first
decision holds the operator lock while it waits for a subject lock that the test holds, and the second decision queues
behind it with the same code. In each order the readiness of generation 1 ends, and the loser stays refused with a
later unused code.

### 6.2 Lost reply

- A lost answer to a confirmation is recovered by a read of the receipt of the exact operation. The read takes no code,
  acts on nothing and is the same each time.
- A second confirmation with a new code after a commit acts on nothing and does not use the code.
- A refused confirmation does not consume the challenge. A retry with an unused code within the 300 seconds works.
- A different browser gets nothing. A superseded receipt does not read as current.
- Proof: `a2ae_lost_reply_reads_one_receipt_and_never_acts_twice`, with A2g and A2m.
- Proposed (OD-W-NEW-ownerreceipt): the read returns the pairing and its present state to the browser token that
  prepared it, while that token is live. Before a decision the state is `PREPARED` or `EXPIRED`. After a decision the
  receipt state is `CURRENT`, `SUPERSEDED`, `WITHDRAWN` or `FENCED`. These six are the K1 enum of Section 7.1. A
  withdrawal has a receipt too. The lab returns nothing for a withdrawal or a superseded receipt now.
- At the machine: a lost receipt leaves the candidate key as a candidate. The administrator program asks for the
  receipt of its own operation again. It never makes a second offer for the same operation.

### 6.3 Revoke

- A revocation or a new enrollment changes the enrollment identity under the device lock. The current owner then stops
  being current and each readiness ends at once. A waiting confirmation reads the new subject after its wait and is
  refused. The owner of the revoked enrollment cannot withdraw on the new enrollment. A fresh pairing can follow.
- A fence by the administrator sets the subject not eligible and rotates the epoch. No owner key is needed.
- Proof: `a2ae_revoke_that_wins_the_device_lock_refuses_the_waiting_replacement` and
  `a2m_session_changes_and_uncertainty_require_new_reviews`.

### 6.4 Restore

- **A known restore of the Hub.** The restore procedure fences each owner subject before the Hub serves. The fence
  rotates the epoch. Each restored challenge, receipt and readiness is then refused, also after a reopen. The Hub
  refuses a key that the restored rows hold (the `first` key of the test). It cannot know a key whose decision the
  restore erased (the `replace` key of the test): in the model that key can pair again after the reopen. Only the
  retired-key list of the machine journal (Section 4.7, T3) can refuse it, and that list is not built. A fresh pairing
  with a new key is thus the only safe way back, if the machine journal holds. Proof:
  `a2ae_known_restore_fences_restored_approvals_until_a_fresh_pairing` (the Hub side only).
- **Reopen (proposed for OD-W-NEW-ownerreopen).** After a withdrawal, a fence or a known restore, the operator reopens
  the subject in a separate browser action with a fresh code. The reopen sets the subject eligible in a new epoch and
  writes the audit action `Activate` (Section 4.5). The next pairing is a Replace with a new key that names the last
  known owner as predecessor. The lab models the reopen only as `eligible` set again by hand.
- **The machine after a Hub restore.** Its journal can hold a later generation and keys that the restored Hub does not
  know. The administrator program refuses a challenge with a lower generation unless the administrator confirms a
  restore notice that names the new epoch. It refuses each key of its retired list.
- **A restore of the machine journal only.** The Hub holds a later generation. The restored machine offers an old
  predecessor and gets the `CONFLICT` of the row "Subject changed" of Section 5. Not rehearsed: the lab has no machine
  journal (Section 8, T3).
- **A silent restore of both stores to a matching past** can bring back a receipt and a key that were retired. Neither
  side can see it. This record does not claim to find it.
- After a known restore, a generation number can come back. Section 4.4 thus binds the epoch and the owner fingerprint
  too. OD-W-NEW-ownerreopen asks whether the Hub must also resume above the generation of the machine journal.

## 7. Proposed contract changes

Each block is a proposal for the ruling of OD-W-NEW-ownercontract. The names are proposals too: K10 Section 15.10
says the code commit takes the exact K1 text (CON-002).

### 7.1 K1 (`contracts/schema.graphql`): browser checks

After `input HostingApprovalInput { … }`:

```diff
+"The action of a machine owner pairing (OD-W62, R-906)."
+enum MachineOwnerAction { PAIR REPLACE WITHDRAW }
+"The present state of a pairing: PREPARED or EXPIRED before a decision; CURRENT, SUPERSEDED, WITHDRAWN or FENCED for its receipt."
+enum MachineOwnerPairingState { PREPARED EXPIRED CURRENT SUPERSEDED WITHDRAWN FENCED }
+input MachineOwnerConfirmation {
+  operation: ID!
+  "The Hub key identifier and the owner key identifier that the machine showed."
+  hubKeyId: String!
+  ownerKeyId: String!
+  totpCode: String!
+}
+type MachineOwnerPairing {
+  operation: ID!
+  deviceId: ID!
+  action: MachineOwnerAction!
+  generation: Int!
+  hubKeyId: String!
+  ownerKeyId: String!
+  previousKeyId: String
+  expiresAt: DateTime!
+  state: MachineOwnerPairingState!
+}
+"The current owner of a machine. Not secret."
+type MachineOwner {
+  generation: Int!
+  ownerKeyId: String!
+  decidedAt: DateTime!
+}
```

In `type Query`, after `hostingReview(id: ID!): HostingRequest`:

```diff
+  "The pairing that this browser token prepared, or null. Self-hosted same-origin browser only, never an API key."
+  machineOwnerPairing(operation: ID!): MachineOwnerPairing
```

In `type Mutation`, after `approveHostingRequest(input: HostingApprovalInput!): HostingRequest!`:

```diff
+  "Prepare one five-minute pairing for the waiting machine offer. Self-hosted same-origin browser with WRITE scope only, never an API key."
+  prepareMachineOwnerPairing(deviceId: ID!, action: MachineOwnerAction!): MachineOwnerPairing!
+  "Confirm the prepared pairing in the browser that prepared it, with the compared key identifiers and a fresh authenticator code. CONFLICT for a changed, expired or stale pairing; FORBIDDEN for a code refusal."
+  confirmMachineOwnerPairing(input: MachineOwnerConfirmation!): MachineOwnerPairing!
```

In `type Device`, after `deviceKeys: [DeviceKey!]!`:

```diff
+  "The current machine owner, or null when there is none or the owner subject is fenced. Not secret: a login, a linked CLI and an API key with read scope can read it."
+  machineOwner: MachineOwner
```

The browser checks of the two mutations and of `machineOwnerPairing`, in this order: operator only; kind `browser`, a
person, scope `WRITE`; `SameOrigin`; self-hosted (no hosted cloud key file); then the locks of Section 4.3. These three
roots are for the self-hosted same-origin browser only: no API key, no agent, no MCP tool and no `anima` command.

`Device.machineOwner` is a different case. It is a read that is not secret, as the key fields of a device in K10
Section 15.10: a login, a linked CLI and an API key with read scope can read it, and a later `anima device show` and
the MCP device tool may show it. MCP-005 forbids a tool that makes a trust decision. It does not forbid this read.

CMD-031 needs a command for each root field of K1, or an exception with its reason. The proposed rows of
`crates/anima-cli/tests/it/coverage/k1_exceptions.rs`, in the style of `Mutation.approveHostingRequest`, go in the code
commit of A2af:

```diff
+    (
+        "Query.machineOwnerPairing",
+        "the separate self-hosted browser that prepared the pairing reads its exact receipt after a lost reply; the administrator program reads its own receipt through the daemon (OD-W62)",
+    ),
+    (
+        "Mutation.prepareMachineOwnerPairing",
+        "the separate self-hosted browser operator prepares one five-minute pairing against the offer of the machine administrator (OD-W62, R-906)",
+    ),
+    (
+        "Mutation.confirmMachineOwnerPairing",
+        "the separate self-hosted browser operator confirms the compared fingerprints with a fresh action-bound factor (OD-W62, R-906)",
+    ),
```

### 7.2 K2 (`contracts/database.md`): generations

New row in "Ownership and ranges", in the `devices` range, with the next free number at implementation:

```diff
+| next free in 0100–0199 (A2af, OD-W62, R-906) | devices | `devices` | `owner_subjects` (`device_id uuid pk fk -> devices.devices on delete cascade`, `enrollment uuid not null`, `epoch uuid not null`, `generation int not null default 0 check (generation >= 0)`, `eligible boolean not null`). `owner_offers` (`device_id uuid pk fk cascade`, `administrator_session uuid`, `administrator_key bytea`, `owner_key bytea`, `action`, `received_at`; one waiting offer per device). `owner_challenges` (`operation uuid pk`, `device_id fk cascade`, `operator_id uuid fk -> access.operators on delete cascade`, `browser_token uuid fk -> access.api_tokens on delete cascade`, the subject snapshot, the sessions, `owner_key`, `digest bytea unique` of 32 bytes, `issued_at`, `expires_at` checked to be at most 300 seconds after `issued_at`; no table refers to it). `owner_decisions` (pk `(device_id, generation)`, `operation uuid unique`, `hub`, `enrollment`, `epoch`, `action`, `owner_key bytea unique` for all devices, `previous_key`, `operator_id`, `browser_token`, `decided_at`; no foreign key: the device, the operation, the operator and the browser token are copied values). `owner_withdrawals` (pk `(device_id, generation)` fk -> `owner_decisions`, `operation uuid unique`, `operator_id`, `browser_token`, `decided_at`; copied values, as for a decision). The enrollment path of `metrics` changes `owner_subjects.enrollment` under the device lock. A change of `eligible` to false rotates `epoch`. A logical backup keeps these tables; a known restore fences them. |
```

The lab table `pairing_lab.subject` is the model of `owner_subjects`. The subject, the offer and the challenge point only
into `devices` and into `access` (a lower range), as the rule of K2 asks. The enrollment is a copy, not a foreign key
into `metrics`.

A decision and a withdrawal are also the receipts. They do not depend on the life of a browser token (R-890: a
replacement makes earlier proof ineligible). They have no foreign key to a challenge, a browser token, an operator or a
device: they copy these as values. Thus the prune of expired browser tokens (one `delete` in `prune` of
`fleet/access/store.rs`), the removal of an operator and the deletion of a device never fail on them and never delete
them. A challenge has no dependent row, so each of these deletes takes it. An owner key stays unique for all time,
also after its device is deleted, so a retired key cannot pair again. The read of Section 6.2 compares the copied
`browser_token` with the live token of the caller, so it returns nothing after that token ends.

### 7.3 K3 (`contracts/hub-domains.md`): locking and audit

In "devices (WP-06)", after the list of the functions of CR-24:

```diff
+(A2af, OD-W62) The owner pairing state of a device. Each function takes a connection that holds the device lock (`lock`):
+
+```rust
+pub struct OwnerSubject { pub enrollment: Uuid, pub epoch: Uuid, pub generation: i32, pub eligible: bool }
+pub async fn lock_owner(conn: &mut PgConnection, id: DeviceId) -> Result<Option<OwnerSubject>, Error>;      // FOR UPDATE, step 4
+pub async fn current_owner(conn: &mut PgConnection, id: DeviceId) -> Result<Option<OwnerTuple>, Error>;    // FOR SHARE; jobs admission and dispatch
+pub async fn rotate_owner_enrollment(conn: &mut PgConnection, id: DeviceId) -> Result<(), Error>;          // metrics enrolment, token replacement and revocation
+pub async fn fence_owner(conn: &mut PgConnection, id: DeviceId, reason: FenceReason) -> Result<(), Error>;  // new epoch, not eligible
+```
+
+The lock order of a pairing is: `access.operators`, `access.api_tokens`, `devices.devices`, the owner subject, the
+challenge, the code claim, the decision, then `events::audit` last. No caller takes an earlier lock after a later one.
```

In the "Allowed domain dependencies" list, no new edge: `hosting` already imports `access`, `devices`, `events` and
`jobs`; `metrics` and `jobs` already import `devices`. The `hosting` GraphQL module serves the two mutations. The
audit entry of Section 4.5 is written in the same transaction.

### 7.4 K7 (`contracts/conventions.md`): redaction

In "Logging (process log)", after the line of K12:

```diff
+- (A2af, OD-W62) Never log a pairing nonce, digest or signature, the one-use code, an administrator session key or an
+  owner private key. Log the route template, `operator_id`, `device_id` and the fixed outcome only. Audit entries
+  carry key identifiers, never public keys.
```

### 7.5 K10 (`contracts/work-route.md`): machine proof

After Section 15.12, a new section:

```diff
+### 15.13 The owner of a machine (A2af, OD-W62, R-906)
+
+- The administrator program, not the daemon, makes the owner key and keeps it outside the folder of the daemon and
+  each work folder. The user of the daemon and of each build cannot open it.
+- The administrator confirmation and the owner possession sign the challenge of Section 4.2 of the A2ae record and the
+  two compared fingerprints. The Hub checks them in the transaction that uses the code.
+- The Hub signs the receipt `anima/source-owner/receipt/1` with the key of the hub (Section 15.9). The machine keeps
+  the newest receipt, refuses a lower generation unless the administrator confirms a restore notice, and refuses each
+  retired key.
+- A local builder identity never replaces the attempt of the Hub.
```

### 7.6 K8 (`contracts/daemon-push.md`): relay

After Section 12, a new section, if OD-W-NEW-ownerroute picks the relay:

```diff
+### 12.1 The owner offer and receipt (A2af, OD-W62)
+
+`POST /daemon/v1/owner/offer`, `GET /daemon/v1/owner/challenge` and `GET /daemon/v1/owner/receipt`, each signed by the
+confirmed device key (K10 Section 15.5). The bodies carry public keys, identifiers and signatures only. The daemon
+keeps none of them after the answer. With no confirmed device key each gets `401 SIGNATURE_REFUSED`.
```

## 8. Rehearsals

The new tests are in
[custody.rs](../../../crates/hub/src/fleet/access/tests/staging/admission/custody.rs). They reuse the A2g fixture, the
A2m signing helpers and the real Access functions. They add no schema.

These are model tests. The pure check `matches`, `lock_factor_account`, `lock_hosting_browser` and
`fresh_hosting_totp` are production code. The store, the recovery read and the restore are the A2g lab model. The
assumptions of the model:

- One synthetic Hub, device and subject row. The lock of that row stands for the device lock and the subject lock.
- The column `tick` is the clock. The Hub key and the administrator key are Ed25519 test keys in memory.
- A revocation or a new enrollment is a new enrollment UUID in the subject row.
- A known restore is the deletion of the rows after the backup, then a fence, in one batch. There is no real backup.
- The test does the comparison of the fingerprints. No writer other than the test changes the lab.
- There is no machine journal, no relay and no Hub-signed receipt.

Delete these five tests when the A2af tests of the real store and mutations cover the same four cases.

| Test | What it proves |
| --- | --- |
| `a2ae_a_replacement_that_wins_the_race_refuses_the_queued_withdrawal` | The replacement holds the operator lock first; the withdrawal queues behind it with the same code. The replacement wins, the earlier readiness ends, and a later unused code cannot revive the withdrawal. The receipt of the winner reads the same. |
| `a2ae_a_withdrawal_that_wins_the_race_refuses_the_queued_replacement` | The other order. The withdrawal wins, each readiness ends, and a later unused code cannot revive the replacement. |
| `a2ae_revoke_that_wins_the_device_lock_refuses_the_waiting_replacement` | A revocation holds the device lock. The confirmation waits, then reads the new enrollment and is refused. The revoked owner cannot withdraw. A fresh pairing works. |
| `a2ae_lost_reply_reads_one_receipt_and_never_acts_twice` | A wrong code keeps the challenge open. After a commit, a new code acts on nothing and stays unused. The read is the same each time and closed to another browser. A superseded receipt is not current. |
| `a2ae_known_restore_fences_restored_approvals_until_a_fresh_pairing` | A restore to an earlier generation with a fence refuses a restored unsent challenge, the replayed lost decision, the restored receipt and readiness, also after the reopen. A fresh key pairs. A key that the restored rows retired stays refused. |

A mutation check of the race tests, in place and then restored with `git checkout --`: the current-owner check of a
withdrawal in `unavailable()` of `admission.rs` was changed to compare the next generation
(`p.subject.generation + 1`). `a2ae_a_withdrawal_that_wins_the_race_refuses_the_queued_replacement` failed (it got
`(None, Some(2))` for `(Some(1), None)`), and `a2m_withdrawal_retires_readiness_and_competing_operations` failed.
`a2ae_a_replacement_that_wins_the_race_refuses_the_queued_withdrawal` and the nine other tests passed. Thus only the
withdraw-first order of the race reaches that check with a current owner. In that order three guards refuse the
loser together: the subject is not eligible, the withdrawal row exists and the epoch is new. This record did not
mutate them one at a time.

Commands and results are in Section 12.

## 9. Workflows

| Workflow | Command or tool | Permission | Refusal and reason | Retry | Test |
| --- | --- | --- | --- | --- | --- |
| Offer | Administrator program at the machine (A2af names it) | Machine administrator, not the daemon user | Relay refused with no confirmed device key (`SIGNATURE_REFUSED`) | A new offer | A2af |
| Prepare | `prepareMachineOwnerPairing` in the Hub browser page | Self-hosted, same origin, browser, `WRITE` | Section 5 | Prepare again | A2g, A2m |
| Confirm at the machine | Administrator program | Machine administrator | Local refusal: Hub key, generation, predecessor or retired key | Prepare again | A2af |
| Confirm in the browser | `confirmMachineOwnerPairing` | The browser that prepared it, fresh code | Section 5 | Section 6 | A2ae, A2g, A2m |
| Recover | `machineOwnerPairing` | The browser that prepared it | `null` | None needed | A2ae |
| Inspect | `Device.machineOwner`, a later `anima device show` and the MCP device tool | Login, linked CLI, API key with read scope (not secret, K10 Section 15.10) | None | None | A2af |
| Withdraw | `prepareMachineOwnerPairing(action: WITHDRAW)`, then confirm | As prepare and confirm; the current owner key signs | Section 5 | None after a commit | A2m, A2ae |
| Fence and reopen | A later Hub command and browser action | Operator with a fresh code | Section 5 | Prepare after a reopen | A2ae (fence only) |

The two mutations and the read `machineOwnerPairing` are for the self-hosted same-origin browser only: no API key, no
agent, no MCP tool and no `anima` command (the K1 exceptions of Section 7.1). `Device.machineOwner` is a read that is
not secret; an API key and the MCP device tool may show it (K10 Section 15.10). MCP-005 does not forbid that read.

## 10. Open decisions

These rows are in Section 7 of [decisions.md](../../plan/decisions.md), after OD-W62:

- OD-W-NEW-ownercontract: accept the contract changes of Section 7.
- OD-W-NEW-ownerkey: the algorithm and the custody of the owner key.
- OD-W-NEW-ownerroute: the relay of the offer, the challenge and the receipt.
- OD-W-NEW-ownerreceipt: the recovery read and the receipt of a withdrawal.
- OD-W-NEW-ownerreopen: reopen after a withdrawal, a fence or a known restore, and the removal of the operator.

The Needs cell of A2af names these five rows. `bun run quality:register` ran. It does not list them in
[operator-queue.md](../../operator-queue.md): the queue takes only decision numbers that end in digits, so it lists no
`NEW` placeholder (the Hosting row OD-NEW-h10k8 is not listed either). The coordinator gives the numbers.

## 11. Shared assumptions for A2ah and A5f

- The lock order of Section 4.3, with `access` before `devices`, `devices.devices` before each state of a device, and
  the audit last.
- The generation rules of Section 4.4: a generation only rises, an epoch never comes back, a binding is the full
  tuple, and readiness is derived under the lock at admission and dispatch.
- The known-restore fence: the restore procedure fences before the Hub serves, and an explicit reopen follows. If A2ah
  or A5f defines one fence for all Hub state, the owner subject uses it.
- No shared schema changed. The `devices` range number is the next free number at implementation.

## 12. Commands and results

All runs used a throwaway PostgreSQL 17. `DATABASE_URL` was not set.

The first version (commit `491e95899`), with four A2ae tests:

| Command | Result |
| --- | --- |
| `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub a2ae` | 4 passed |
| `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub a2g_ a2m_ a2ae_` | 11 passed (A2g 3, A2m 4, A2ae 4) |
| The A2ae filter 8 times in a row, to look for a race that fails | 8 runs, 4 passed in each |
| `bun run gates:changed`, run 1 | documents, fmt and clippy passed. rust-test stopped at 1 failure in 1856 tests: MET-017 (`floods.rs:71`, 503 for 200) at a load of 60 on this computer. The 4 A2ae tests passed |
| `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub met_017_a_node_whose_two_turns` | 1 passed. The MET-017 failure was the load, not this change |
| `bun run gates:changed`, run 2 | documents, fmt and clippy passed. rust-test stopped at 28 failures in 3933 tests. Each one is PostgreSQL "No space left on device" when it applied the migrations: the disk of this computer was full. The 4 A2ae tests passed |
| The gates after rust-test, one at a time: `deploy-maps` (5 files), `docker-patches`, `quality:limits`, `quality:names`, `quality:imports`, `quality:baseline -- --base origin/dev` | each passed (98 deploy tests) |
| `bun run quality:documents` | `documents: ok` |

After the independent review (commit `67ff15103`, five A2ae tests). Each cargo command had `CARGO_INCREMENTAL=0`:

- `bun quality/bin/with-postgres.ts cargo nextest run -p anima-hub -E 'test(/a2ae_|a2g_|a2m_/)'`: 12 passed (A2g 3,
  A2m 4, A2ae 5). The first build of the two forced-order tests failed: they waited 8 seconds and stopped, because a
  transaction keeps one snapshot of `pg_stat_activity`, so the holder never saw the second waiter. The helper now
  clears the snapshot before each count.
- The filter `test(/a2ae_/)` 3 times in a row: 5 passed in each.
- The mutation of Section 8 (`--no-fail-fast`): 10 passed, 2 failed, as Section 8 says. The file was then restored
  with `git checkout --`, and the 12 tests passed again.
- `cargo fmt --check -p anima-hub`: pass.
- `cargo clippy -p anima-hub --all-targets -- -D warnings`: pass, no warning.
- `bun run quality:limits`: `limits: ok`. `bun run quality:names`: `names: ok`.
- `BASE_REF=origin/dev bun run quality:clones`: fail, 3 violations. `custody.rs` is a clone of `races.rs` (88 shared
  fingerprints, 48%) and of `controls.rs` (64, 39%); the hub lane has 3 pairs of changed files against 1 at the merge
  base (`controls.rs` and `races.rs`, 35% on `dev`). The same two pairs, with the same counts, were in commit
  `491e95899`; the review commit did not add them. The gate reads names as `N` and literals as `L`, so tests of one
  harness share their steps. The harness has one owner (`Pairing` in `admission.rs`). This gate is not in
  `bun run gates` or a workflow. The coordinator decides if the model tests must be restructured for it.
- `bun run quality:documents` and `bun run quality:register`: `documents: ok`; the register wrote no change.

## 13. Follow-up tasks (proposed)

The coordinator gives the numbers. A2af, as planned, takes the store, the two mutations, the administrator program and
the relay, with disposable keys only. Its Needs cell names the open decisions of Section 10.

- T1. A human check for the custody of the owner key on real machines (a TPM, a Secure Enclave and a root-only file).
  The gates cannot prove the rights of a real machine. The entry goes in
  [need-human-testing.md](../../need-human-testing.md) when the administrator program exists.
- T2. One fence and reopen command for a known restore of the Hub, shared with A2ah and A5f.
- T3. The machine journal of the administrator program: the newest receipt, the retired keys and the restore notice.

## 14. What this record does not prove

It does not prove the custody of a real key, that each software store of Section 3.1 can keep the algorithm that
OD-W-NEW-ownerkey picks, a real enrollment, the relay, the Hub-signed receipt, the machine journal and its
retired-key list, a real restore, or the detection of a silent restore of both stores. Disposable tests only.
