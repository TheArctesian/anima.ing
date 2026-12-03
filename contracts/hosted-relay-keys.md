# The report of the keys of a hub to the relay of Anima.ing

Status: **proposed**, version 0.1, 2026-12-03. R-NEW-relaykeys asks for the check of keys; the words of this text are not approved (HM-D39 of [hosted-mode.md](../docs/proposals/hosted-mode.md), Section 6.13.6). Task HM-T60 builds the half of the hub. The relay controller is in the private pool service. After approval this text changes only by a ruling (CON-001).

## 1. Who reports

The link of a hub (`anima-link hub`) reports to the relay controller over HTTPS. It takes two options:

- `-relay-keys <https URL of the controller>`
- `-relay-keys-token-file <absolute path of a file that holds the token of the hub>`

`anima-local-hub run` takes `--relay-keys <URL>` and `--relay-keys-token-file <absolute path>` and passes them to the link. With neither option the link reports nothing and does as it does today. One option without the other is an error at start.

The pool service makes the token of a hosted hub and gives both options at the launch of the hub. How a self-hosted hub gets a token is not in this text (HM-D38).

## 2. The report

`PUT <controller>/v1/relay/keys`, with `Authorization: Bearer <token>` and this JSON body:

```json
{
  "keys": [
    { "key": "nodekey:<64 hex digits>", "kind": "hub" },
    { "key": "nodekey:<64 hex digits>", "kind": "check" },
    { "key": "nodekey:<64 hex digits>", "kind": "device" },
    { "key": "nodekey:<64 hex digits>", "kind": "invite", "until": "2026-12-04T10:00:00Z" }
  ]
}
```

| `kind` | The key | In the list |
| --- | --- | --- |
| `hub` | The public key of the hub. | Always, one. |
| `check` | The public key of the start check (HMD-095). | Always, one. |
| `device` | The key of a permitted device, and its next key during a renewal (LNK-005). | Each one that has not expired. |
| `invite` | The temporary key of an open invite (LNK-003). | Each open invite, with `until`, the time when it ends. |

A report holds the whole list of the hub at the time when it is sent. It replaces the list that the controller held for the token. The controller does not admit, at its next connection, a key that the list does not hold. The hub sends one report at a time.

## 3. When the hub reports

- At a start, before the link connects to the relay.
- Before the link announces or switches to the relay (HMD-079).
- Before the hub gives out an invite, answers a join, or answers a renewal with the next key. The hub waits for `204`.
- After a device is removed, and after an invite is used or ends.
- At least one time each 24 hours.

## 4. The answers

| Answer | Meaning |
| --- | --- |
| `204` | The relay admits each key of the list from now. |
| `400` | The body does not have this form. |
| `401` | The token is not known. |
| `403` | This hub must not use the relay. |
| `413` | The list is longer than the controller takes. The controller takes at least 1024 keys. |
| `429` | Too many reports. `Retry-After` gives the seconds. |
| `5xx`, or no answer in 5 seconds | The controller did not take the list. |

When the answer is not `204`:

- The hub does not give the invite. It refuses the join or the renewal and says that the relay did not take the key. The device keeps its current key.
- A removal still applies on the hub at once (LNK-004).
- The hub reports again, with a wait that grows to at most 5 minutes.
- At a start, the link goes on to the relay. The relay refuses a key that the controller does not hold, and the start fails as it does today (`ErrRelay`).

## 5. What the controller keeps

For each key: the key, its kind, the hub of the token (and its account, if one exists), `until`, and the time of the last report. Nothing else. It deletes a key when a report leaves it out, when `until` passes, 30 days after the last report of the hub, and when the hub or the account is deleted. The controller answers the check of `derper` (`-verify-client-url`), which is the protocol of `derper` and not a text of this repository.

## 6. Secrets and personal data

The token is a secret: it is in no log, event or error. The report holds public keys only. It never holds a hub address, a pre-shared key, the text of an invite, the name of a device or an IP address (LNK-008). A public key identifies a device, so it is treated as personal data (HMD-098).

## 7. The limits of the check

The relay checks a key one time, when the client connects. A key that is removed does not end a connection that is open. The hub stays closed to a removed device (LNK-002).
