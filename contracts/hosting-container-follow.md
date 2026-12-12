# Operator container log follow

| Item | Value |
| --- | --- |
| Document | Additive K1, K2, K3 and K10 amendment under CON-001 |
| Date | 2026-12-11 |
| Status | Exact H92 follow approved for disposable implementation in [R-NEW-h92follow](../docs/rulings.md#r-new-h92follow--operator-container-log-follow). Production activation is separate. |

## Operator surface

The signed-in operator starts one follow of one full lowercase Docker ID on its exact machine. The caller supplies a new random request UUID and a tail of 0 to 1,000 lines. The same request and exact arguments return the same receipt. Different arguments conflict. A lost start reply can be recovered by the original request UUID. A receipt from an earlier Hub instance never starts collection again.

K1 adds `startContainerFollow`, `containerFollowStatus`, `pageContainerFollow` and `stopContainerFollow`. These operations use the same Login, Browser or linked CommandLine credential for the whole receipt. Browser uses a same-origin cookie. The Access check locks and rechecks the exact operator, token, linked parent when present, absolute expiry and idle expiry. A changed parent ends that follow. A false or expired credential receives no lines, including when the caller is another credential of the same operator. An API key, Builder or declared agent receives `FORBIDDEN`. A foreign or unknown follow has the same unavailable shape.

Status returns the safe receipt only. Stop discards the raw buffer before acknowledging. Only the single fixed GraphQL page document in [the HTTP transport](../crates/hub/src/routing/graphql/container-follow.graphql) can copy raw lines. It must be one JSON HTTP POST. WebSocket, aliases, fragments, directives, mixed fields, batches and alternate nested selections cannot carry private output. The route uses private no-store and a global in-flight response limit. Finite snapshots keep their own operation, controls and bounds. MCP-004 refuses raw logs, follow controls, cursors and derived log summaries.

A follow expires 900 seconds after start, including queue time. One eligible signed holder may claim it during the first 15 seconds. At most two follows can be pending or running per device and 16 per Hub. One accepted foreground page extends the reader by at most 20 seconds. Neither status, refused requests nor invalid cursors extend it. The caller waits on each page and polls every two seconds while open. A lost answer can be retried with the same in-memory cursor. The terminal reasons are `STOPPED`, `EXPIRED`, `HOLDER_LOST`, `TARGET_LOST`, `SOURCE_RESET` and `UNAVAILABLE`.

## Private custody

Each Hub and daemon follow has at most 1,000 sequenced entries and 256 KiB of raw text in memory. The Hub aggregate raw ring quota is 4 MiB. A normalized UTF-8 line is at most 4 KiB, with a cut flag. A page has at most 200 entries and 64 KiB of text including delimiters. Render text plainly and do not place it in the clipboard, a file, generic job output, audit, logs, notifications, diagnostics, crash uploads or backups. Stop, expiry and loss of a current proof drop the ring. Cursor authentication binds the exact credential, parent, device, target, attempt, memory generation, next page sequence and expiry. A retained range can be replayed without assigning new sequences. A missing range produces a fixed retention, source dropped or source reset gap.

K2 adds only `jobs.container_follows` with the opaque follow and request IDs, exact operator credential and linked parent, target, bounded tail, times and terminal reason. The dual audit entries hold the opaque ID, target, device, time and fixed outcome. No raw line, cursor, presence proof or fingerprint enters this relation or the ordinary work relations. Keep the request receipt for at least its original lifetime.

## Machine and enrolled authority

The worker advertises the `container_follow` host type and signed Claim member `containerFollowV1: true`. A current owner checks the exact container against K10 §6.4.3 and binds it to a verified current local engine and live container incarnation. Rootful direct Docker is the only proposed real stream for this slice. Unsupported or ambiguous engines remain unavailable. A changed engine, container, Protected policy or owner pairing ends the worker. The claim takes no Docker mutation slot and contains no generic job files, scripts or SSH access. There is one holder and one attempt. Never switch machines or containers on an existing receipt.

Metrics verifies the original W7 bytes and rechecks the same confirmed signer, exact current bearer and daemon source under the holder transaction before passing a typed private chunk to Jobs. A new narrow K3 enrollment check owned by Metrics locks the exact device and its current daemon row. It supplies an in-memory authenticator and the credential deadline for that device. The authenticator changes when the bearer or confirmed signer changes, cannot authorize outside this Hub instance and is never persisted or returned over an API. Initial enrollment proof is pinned before queueing. Reader, claim and report compare the same proof under the device and daemon locks, then check the exact Access session before ring operations. Revoke, re-enrollment or renewal retires the old follow. The check shares no raw Metrics row, credential, key material or generic access.

Only `containerFollowV1` carries private data in a signed report. It is removed before generic work routing and refused if malformed, duplicated or paired with ordinary log, progress or result fields. A chunk carries the first source sequence and either up to 64 entries totaling at most 32 KiB or a verified source gap. A lost reply can retry the same bounded batch. Only an identical accepted retry can reuse the prior next-source acknowledgement. A changed retry or an unexplained source jump ends the attempt. The Hub acknowledgement holds the next source sequence and positive remaining seconds bounded by the earlier of the reader, absolute expiry and holder lease. The worker subtracts the time spent sending and receiving it. R-820's two-second reporting cadence remains a daemon rule. The local owner socket uses a separate bounded follow frame. Its raw frames never enter the ordinary owner reply or work journal.

## Release evidence

Exercise signed original body, confirmed-signer replacement, wrong holder, rotated or revoked enrollment, expired parent and child sessions, same-origin exact HTTP POST, malformed or duplicate inputs, changed and identical retry, wrong cursor, overflow, gaps, worker deadline, stopped or replaced container and Hub restart with disposable fixtures. Deliberately log synthetic data and check refusal replies, operator-safe receipts, generic jobs and audit. Visual checks use synthetic lines. The production memory profile and real Docker activation require a separate review.
