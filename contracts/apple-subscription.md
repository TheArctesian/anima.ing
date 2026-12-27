# Solo bought through Apple: the iPhone and iPad application and the account

Status: **proposed**, version 0.1, 2026-12-27 (R-NEW-applesolo; task M5-10 of [mobile-plan.md](../docs/plans/mobile-plan.md)). It changes only by a ruling after its acceptance (CON-001). The account site, in its private repository, answers. The shell of the application asks. The web view gets no signed transaction and no token.

## 1. What the application shows

`POST <cloud>/v1/hub/apple` with the bearer token of the account and no body. `200` with a JSON body and `Cache-Control: no-store`:

| `state` | Other members | Meaning |
| --- | --- | --- |
| `off` | None | Nothing is for sale here: the sale is off, the account has no hub, or a payment is open. |
| `card` | None | The account pays for its plan on the account site. |
| `offer` | `product`, `token` | The account can buy. `product` is the identifier of the product in the App Store. `token` is a UUID that the application gives to StoreKit as `appAccountToken`. |
| `apple` | `until`, `renews`, `failed` | Apple is paid for the plan. `until` is the end of what is paid (ISO 8601, or `null`), `renews` is `false` after a cancel, and `failed` is `true` while Apple tries a payment again. |

The price is not in the answer. StoreKit gives it in the currency of the person (R-434).

## 2. A purchase or a restore

`POST <cloud>/v1/hub/apple/purchase` with `{ "transaction": "<the signed transaction of StoreKit>" }`. The site checks the signature of Apple, asks Apple how the subscription stands, and moves the hub. The request is safe to send again. `200` with `{ "state": … }`:

| `state` | Meaning | The application |
| --- | --- | --- |
| `solo` | The hub is on Solo. | Finishes the transaction. |
| `lapsed` | Apple is not paid now, as with a restore of an old subscription. | Finishes the transaction. |
| `other_account` | The subscription belongs to a different Anima.ing account. | Finishes the transaction. |
| `waiting` | The hub cannot change yet. | Keeps the transaction and sends it again later. |
| `card` | The account site is paid for a plan already. | Keeps the transaction and says so. |

`400` with the code `invalid_transaction`: Apple did not sign it for this application, or it does not count for this account. The other errors are those of `/v1/hub`.

## 3. Secrets

The signed transaction and the token go into no log, URL or error (LOG-007).
