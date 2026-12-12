# H89 recorded application configuration

| Item | Value |
| --- | --- |
| Document | Additive K1, K2, K3, K10 and W7 amendment under CON-001 |
| Date | December 11, 2026 |
| Status | Exact typed read, additive transport and disposable implementation approved in [R-NEW-hostingconfiguration](../docs/rulings.md#r-new-hostingconfiguration--recorded-application-configuration). Production activation is separate. |

## Scope

Return the locally recorded restart declaration for each bounded service of one managed application on one exact device. The record names a distinct settled version and the Hub's receipt time. It describes the declaration in the installed form. It does not derive engine defaults, live health, data rollback or a Docker restart impact. A missing declaration is null. Earlier installations without a verified settlement stay unavailable.

The public read runs no device operation and makes no change. Saved drafts, difference review, new write authority and settings submission are outside this amendment.

## K1 and access

Add the following types and field to K1.

```graphql
enum ManagedApplicationConfigState { RECORDED UNAVAILABLE RECONCILING }
enum ManagedApplicationRestartMode { NO ALWAYS UNLESS_STOPPED ON_FAILURE }

type ManagedApplicationRestartPolicy {
  mode: ManagedApplicationRestartMode!
  failureLimit: String
}
type ManagedApplicationServiceConfig {
  service: String!
  restartPolicy: ManagedApplicationRestartPolicy
}
type ManagedApplicationConfigVersion {
  version: ID!
  recordedAt: DateTime!
  services: [ManagedApplicationServiceConfig!]!
}
type ManagedApplicationConfig {
  applicationId: ID!
  deviceId: ID!
  state: ManagedApplicationConfigState!
  recorded: ManagedApplicationConfigVersion
}

extend type Query {
  managedApplicationConfig(applicationId: ID!, deviceId: ID!): ManagedApplicationConfig
}

extend enum KeyPermission { APPLICATION_CONFIGURATION }
input ApplicationConfigurationScopeInput {
  applicationId: ID!
  deviceId: ID!
  expiresAt: DateTime!
}
type ApplicationConfigurationScope {
  applicationId: ID!
  deviceId: ID!
  expiresAt: DateTime!
}
extend input ApiKeyInput {
  applicationConfiguration: [ApplicationConfigurationScopeInput!]
}
extend type ApiKey {
  applicationConfiguration: [ApplicationConfigurationScope!]!
}
```

A Login, Browser or linked operator CommandLine session may read authorized managed installations. An Agent WRITE key needs the independent `APPLICATION_CONFIGURATION` permission and an exact live grant. The D-23 root gate applies through aliases and fragments. Other credentials are refused. A scoped key receives null for a wrong, expired, unknown or retired grant or mismatched target. The read checks the stored issuer, credential expiry, idle deadline, enrolled machine and installation generation in one snapshot with the selected record. A linked CLI credential must have a live Login or Browser parent of the same operator. After the query returns, check the authoritative Hub clock against the earliest requesting credential, idle, parent and grant deadline from that snapshot before returning any protected result. Results are not cached across reads.

Only the existing Login or Browser key-creation path can issue this grant. Use one to eight unique canonical app/device tuples and future expirations bounded by the key and current issuer deadlines. Recheck the exact installed binding and principal under the existing creation transaction locks. Existing device access and key issuance rules apply. Record the scope and expiry in operator-only key administration and audit. Grants are immutable and disappear on key revocation. Remove, re-enrollment or rebind retires the scope. An otherwise permitted operation on a key still needs its own authority.

## Private persistence and settlement

Use H82's exact installation lifetime. Stamp Apply, Back and Remove at their existing queue transaction with their application, device and generation. Under the existing serialized claim, clear any former recorded configuration for that app and device before offering a version-changing item. This includes old or unstamped items that existing authority allows. Only a current stamped Apply or Back can publish a new version after a successful local settlement. The exact claim and attempt must match, and the existing installed binding must still be valid. An old or stale attempt may not publish. Removal retires the record with the binding.

Assign each accepted settlement a distinct opaque revision, including Back to an earlier equal declaration. Preserve a current accepted record when ordinary job rows age out. An active unresolved claim is Reconciling. Missing, omitted, downgraded or unconfirmed proof after an ordinary terminal result is Unavailable. An altered or stale replay does not publish. A replay of the same accepted result does not create another revision. Store only the typed service projection and private provenance. No raw source or digest is returned by K1.

Track these data in Jobs-owned private work stamp, current snapshot and grant relations. Add the new permission after the permission migrations that it extends. Keep their already published SQL checksums. On daemon enrollment replacement or revocation, the existing Metrics transaction calls Jobs to invalidate the exact device’s H89 work stamps, current snapshots and grants. Lock its application bindings in ID order before invalidating; issue a new grant only from current verified configuration. Ordinary token renewal and W7 key rotation preserve the stored enrollment boundary. A settlement is readable only before the acceptance transaction’s current daemon credential deadline and while the device takes its metrics from the daemon. Routine renewal does not extend existing evidence. A later verified settlement can publish a new observation against the renewed credential. The read requires the existing single active Hub topology so every applicable claim uses the new invalidation fence.

## K10, local owner and W7

A current daemon may add boolean `applicationConfigurationV1: true` to its signed Claim. An older Hub ignores it. A capable Hub adds the same optional flag to the exact offered Apply or Back envelope only for a claimant that advertised support. An older daemon receives the ordinary item without the flag. The daemon always strips the flag from the embedded item before either local command. Local owner capability is discovered with `probe_configuration_v1` and `configuration_v1_available`. Use the separate `item_with_configuration_v1` command only after both sides agree, with the same strict ordinary item JSON. The negotiated Apply or Back reply uses its own versioned terminal form. Missing support leaves the ordinary command and result intact. A failed or lost versioned submission never triggers a second ordinary dispatch.

Capture the local declared settings inside the current item's private store lock, from the exact settled final form and committed project/service/digest evidence, before relinquishing that lock. Inspect `services.<service>.restart` only. Match the existing canonical service name grammar and sort one to 32 unique services. Return the normalized policy and its explicit canonical unsigned decimal retry declaration for `on_failure`, when supplied. Zero expresses an uncapped Docker retry policy. Keep the explicit zero and the omitted declaration as distinct values. Limit the serialized private projection to 8 KiB. No raw Compose, operator files, logs, tokens, digests, command arguments, paths or environment values are reported. The reply's debug output excludes the projection.

The daemon can add the typed top-level `applicationConfiguration` member on the exact signed negotiated Apply or Back terminal report. Verify the original signed body before extracting the member. Reject duplicate critical identifiers, duplicate private members and unknown private fields for publication. Validate the enum, canonical retry count, ordering, count and exact attempt. The existing holder bearer, nonce, key signature and lease checks apply. Recheck the same verified KeyId under the daemon-row lock before accepting typed proof. Strip the member before generic routing, reports, notes, persistence and diagnostics. H75's separate custody digest still covers the original signed bytes. Its authorization and replay predicates remain distinct.

Use the existing K3 Metrics ingest to Jobs report interface with an optional validated H89 projection and confirmed signing provenance, in the same authenticated transaction. Metrics enrollment replacement and revoke may also call the Jobs-private, exact-device invalidation. Jobs takes no lock or read back into Metrics. No new W7 operation or authentication alternative is provided.

## Clients and verification

CLI `application config <app> --device <device>`, MCP `anima_application_config` and the managed application Settings view use the same read. Ordinary inventory, protected container inspection, raw logs and History retain their own authorities. The GUI may show the recorded declaration, version and receipt time only when present.

Disposable verification must cover Apply A, Apply B and Back A with three revisions, wrong device/application/attempt, current key revocation and rotation, forgotten or reinstalled lifetime, old Hub, old daemon, old owner, omission and downgraded evidence, duplicate members, unchanged acknowledgment and a lost report. Verify that neither generic transports nor diagnostics contains a synthetic secret canary.
