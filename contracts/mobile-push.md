# Mobile push enrollment and alert delivery

Version 1. Accepted on 2026-12-21 under R-NEW-phonepush (OD-M41, CON-001).
The [mobile plan](../docs/plans/mobile-plan.md) owns MOB-064 through MOB-072 and tasks M7-2 and M7-3.
This version specifies behavior. Alert payloads use version 2. Native wire encoding awaits the device checks below.

## Operations

This contract covers the signed phone application, its hub and the relay. The current
[version 1 encoder](../crates/hub/src/fleet/notifications/encode.rs) carries a rendered check title and body.
Keep that path for operator-configured check relays only. Do not pass Code data to it.

| Call | Caller and input | Result and failure behavior |
| --- | --- | --- |
| enrollMobilePush | Signed-in phone. Submit the sealed handle, public alert key, expiry and proof of the install. Derive the owner and phone from the authenticated session. | Return the enrollment ID and expiry. An identical retry returns the same enrollment. Rotation invalidates the old handle. Reject expired or mismatched proof. |
| mobilePushEnrollments | Owner of this hub. List only this owner's phones. | Return the enrollment ID, phone ID, platform, expiry and last delivery result. Omit handles, provider tokens and key material. |
| revokeMobilePush | Owner or the enrolled phone for itself. Give the enrollment ID. | Stop sends immediately and queue relay revocation in the same transaction. A repeated revoke succeeds. The same operation runs at sign-out, removal and phone revocation. |
| Relay send | Authenticated hub. One sealed handle and one version 2 alert per target. | Give one MOB-067 outcome per target. Remove a turned-off handle only if it is still the version sent. Bound retries to the lifetime of the alert. |
| Relay revoke | Authenticated hub. Identify the old handle or revoked phone and expiry. | Acknowledge after recording the revocation. Retry an outage from the hub. Retain only the revocation identifiers until expiry. |

On enrollment verify the signed application and bind the handle to the install and the relay environment.
Keep native tokens out of the hub, API responses, errors and logs. Apply MOB-069 before a send.
Expose list and revoke through the CLI and MCP. Enrollment belongs to the signed phone and requires native proof.

For Code, send the version, kind, opaque destination, tag, sequence and fixed wording only.
A new request gets a new tag. A withdrawal advances the sequence on that tag. Keep the highest sequence
through expiry, including a withdrawal received before its alert. Ignore repeats and older messages.
On a tap, use the enrolled hub, authenticate and fetch the thread again. Match the live request and the tag
before opening it. Discard stale, cross-hub or unauthorized destinations. Do not answer from a notification.
Use the sealed payload rules of MOB-070 for checks and OS updates.

## Delivery and revocation

A handle identifies one enrollment generation. Keep one current generation per phone and environment.
Store the handle as a channel secret. Never return it from list or revoke. An enrollment proof binds
the phone, platform, environment, handle, public key and expiry. Validate App Attest for iOS.
An Android build without Google Play services keeps ntfy. It does not enroll with FCM.

Before dispatch, check the active generation, expiry and access again. On rotation revoke the old generation.
Treat a delivery result for an obsolete generation as history only. For each handle record one of sent,
turned off, no handles, refused, failed with retry or failed without retry. A send test has the same rules.
An invalid provider token turns off that generation. A refusal cannot schedule a retry.

Queue a withdrawal for each install that received the alert when the request closes, including closure
on another device. Scope sequence comparisons to one enrollment and tag. A delayed alert cannot revive
a withdrawn request. A different request in the same thread has a separate tag.
Resolve opaque IDs through the authenticated hub. Never open a URL supplied by a notification.

## Verification

Before integration, test rotation during delivery, sign-out during a retry, a stale tap after a second phone
answers, withdrawal before delivery and a phone without Google Play services. Verify native key storage,
the iOS extension and background delivery on physical devices before fixing the wire encoding.
This contract does not activate a relay, add entitlements or register a live provider.
