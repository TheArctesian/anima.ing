# The figures of an account for the page of a hosted hub

Status: **proposed**, version 0.10, 2026-12-30. Version 0.10 adds `card`, the payment card on file, which only the site gives, and the words that Settings, `anima billing` and the MCP tool give it (HM-T71; Section 2.2). Version 0.9 adds `paid_through` for a plan that Apple is paid for (R-974). Version 0.8 adds `hubs[].included` and `hubs[].paused` for an account with several hubs (R-906, answers 8 and 15; HM-T69). Version 0.7 adds `budget`, the monthly usage of the month of now, and the words that Settings, `anima billing` and the MCP tool give it (R-906, HM-T69; Section 2.1). Version 0.6 adds `hubs[].month_price` (HM-D43, R-846) and the readers of task HM-T68: Settings, `anima billing` and the MCP tool `anima_billing_plan`. HMD-073 in form B of [hosted-mode.md](../docs/proposals/hosted-mode.md) Section 6.11 (approved, R-304) says that the page of the hub takes the figures of the account from the account, "in one form, which the contract defines once". This file is that form, as the sessions of the pool (`anima-cloud`), of the account site (`anima-site`) and of the hub agreed it on 2026-11-20. The body is the answer of the pool for an account and a month; the pool owns its members. It stays proposed until the route and the path are built; it changes only by a ruling after that (CON-001). Task HM-T39 builds the client against it.

## 1. Who answers, and to whom

| Way in | Request | Who answers | Sign-in |
| --- | --- | --- | --- |
| A browser at the address of the hub | `GET /_door/usage` on the origin of the hub, no parameter | The door of the pool, itself. It never passes this path to the hub. | The session of the door (its cookie) |
| The desktop and phone application | `POST <cloud>/v1/hub/usage`, no body, beside `/v1/hub` and `/v1/hub/access` | The account site, which gives the body of the pool with no change and adds `owes` and `card` | The bearer token of the account that the shell holds |

The request names no account, no hub and no month: each way in answers only for the account of its sign-in and for the month of now. The hub takes no part: it holds no figure of the plan, of the hours or of an amount, and it serves no route of this contract.

## 2. The answer

`200` with a JSON body; `Cache-Control: no-store` (the door keeps it at most 30 seconds):

```json
{
  "version": 1,
  "period": "2026-11",
  "until": 1795161600,
  "currency": "usd",
  "lines": [
    { "size": "solo", "plan": "hobby", "kind": "running", "seconds": 45000, "hours": "12.5", "amount": 412 },
    { "size": "solo", "plan": "hobby", "kind": "asleep", "seconds": 1800, "hours": "0.5", "amount": 0 }
  ],
  "total": 412,
  "prices_set": true,
  "hubs": [
    { "id": "h1", "state": "running", "size": "solo", "plan": "hobby", "paid_by_another": false, "disk_limit_bytes": 10000000000, "disk_used_bytes": 2500000000, "month_price": { "running": 700, "asleep": 700 } }
  ],
  "budget": {
    "version": 1,
    "period": "2026-11",
    "starts_again": 1796083200,
    "costs_set": true,
    "state": "open",
    "used_percent": 42,
    "warning": null,
    "parts": [{ "part": "compute", "always_on": false, "percent": 42 }],
    "extra": { "on": true, "cap": 2000, "used": 0, "currency": "usd" }
  },
  "owes": false,
  "card": { "brand": "visa", "last4": "4242", "exp_month": 4, "exp_year": 2028 }
}
```

| Member | Meaning | How the page uses it |
| --- | --- | --- |
| `version` | The version of this form, `1`, a member of the body of the pool, so that the door and the site give the same body. The pool writes the members in alphabetical order; the client reads each by its name. | Ignored. |
| `period` | The month of the figures, `YYYY-MM`: the calendar month in UTC. | Read; not shown. |
| `until` | The end of the counted time, in Unix seconds, at most now. | The time of the figures. |
| `currency` | The currency of `amount` and `total`, three letters (ISO 4217, any case); `usd` today. | Made upper case. |
| `lines[].kind`, `lines[].seconds` | Whole seconds of the month up to `until`, by kind `running` or `asleep`. | Hours awake: the sum of the `seconds` of kind `running`. Hours asleep: of kind `asleep`. |
| `total` | The amount of the month so far, before tax, in the smallest unit of `currency`. It comes from the usage record of the pool, from which the invoice comes. | The amount, when the plan is charged and `prices_set` is `true`. |
| `prices_set` | `false` when the pool has no prices. | With `false` and a charged plan, the amount is "Not available just now" and the estimate note is not shown. |
| `hubs[]` | The hubs of the account, as they are now, whatever the period. Never empty in a `200`: the site answers `409` for an account with no hub. | The hub of the page: the entry whose `id` is the first label of the host of the page (`https://<hub id>.hub.anima.ing`), else the only entry, else the one entry whose `included` is `true`. With several entries, none named and no one included entry, the figures are "Not available just now". |
| `hubs[].included` | `false` for a further hub: a hub beside the one that the plan includes, which draws on the monthly usage (R-906, answer 8). `true` for the hub that the plan includes, and for a hub that another account pays for. A pool before version 0.8 leaves it out, which is `true`. | The hub of the page, as in `hubs[]`. A further hub has no price of its own: in the place of the price, "This hub draws on your monthly usage." |
| `hubs[].paused` | `true` while a further hub sleeps because the monthly usage and its cap are used up (R-906, answer 15). A missing member is `false`. | Ignored. |
| `hubs[].plan` | The plan of the hub. `free` is not charged. | The name of the plan, with a capital first letter. With `free`, "Nothing is charged on this plan" in the place of an amount. |
| `hubs[].month_price` | The price of a month of the plan of the hub, before tax, in the smallest unit of `currency`: `running` for a month awake, `asleep` for a month asleep. It comes from the list of prices of the pool, which the invoice uses (HM-D43); this repository holds no price (R-434). A pool before this member leaves it out. | The price of the plan, when the plan is charged and `prices_set` is `true`: one figure "a month" when the two are equal, else both. A missing or wrong `month_price` is no price: the rest of the answer stands. |
| `hubs[].paid_by_another` | `true` when another account pays for the hub, never which account. A pool before this member leaves it out. | With `true`, the words say that another account pays, in the place of the words of the invoice. A missing member is `false`. |
| `hubs[].disk_limit_bytes` | The disk limit of the plan. | "Disk used of the plan". |
| `hubs[].disk_used_bytes` | The bytes that the quota counts as used: all that the hub refers to, the system of the image of the hub included. `null` until the server gives the pool these figures, and when the pool cannot read them. | With `null`, the page shows the limit and no percentage. This figure is not the "data of your hub" that the hub measures (HMD-072); the page shows the two apart. It is larger than the data of the hub by about the size of the system of the image, so the two figures differ even for a hub with almost no data of its own. |
| `budget` | The monthly usage of the account for the month of now (R-906): where it stands, in percent, and the extra use, in the smallest unit of its currency. The pool gives it only while its budget is switched on, and only for the month of now. `null` when the pool cannot read it. | With no `budget`, nothing of the monthly usage is shown, as before version 0.7. Else the rows of Section 2.1. A `null`, a wrong `budget` or a `costs_set` that is not `true` is "Not available just now" for the monthly usage only: the rest of the answer stands. |
| `owes` | Added by the site only (never by the door or the pool): `true` when the last payment of the account failed. No sum. The door leaves it out: the pool does not know it. | With `true`, the page points to the account page. A missing `owes` is `false`, so a browser shows no pointer. Whether the door adds it (from the claim of the hand-over that it holds) is an open decision. |
| `paid_through` | Added by the site only: `apple` when the plan was bought in the iPhone or iPad application ([apple-subscription.md](apple-subscription.md)). Missing in each other case. | With `apple`, "Paid through Apple" in the place of the price, and the words of the invoice say that Apple charges the plan. |
| `card` | Added by the site only (never by the door or the pool): the payment card on file, `null` with no card, missing when not known. | Section 2.2. |

A member that the client does not use (`account`, `lines[].size`, `lines[].hours`, `lines[].amount`, `hubs[].state`, `hubs[].size`, `budget.version`, `budget.account`, `budget.period`, `budget.parts` and any new member) is ignored.

### 2.1 The monthly usage

The members of `budget` that the client uses:

| Member | Meaning |
| --- | --- |
| `state` | `no_budget` (the plan has no monthly usage, as the free plan), `open` (under 100%), `extra` (at 100% or above, and under the cap of extra use), `paused` (just-in-time use waits for the next month). Another word is a wrong `budget`. |
| `used_percent` | The part of the monthly usage used, a whole number; it may be above 100. Not read with `no_budget`. |
| `warning` | `80`, `100` or `null`: the level that the month has reached. |
| `starts_again` | The start of the next month, in Unix seconds: when the monthly usage starts again. |
| `costs_set` | `false` while the pool has no costs. |
| `extra.on`, `extra.cap`, `extra.used`, `extra.currency` | Whether extra use is on, its cap a month and the extra use of the month so far, in the smallest unit of `extra.currency` (three letters, any case). Not read with `no_budget`. |

Settings shows two rows after "This month so far": "Monthly usage", and "Extra use" except with `no_budget`. Each has a value and a hint. In the words, `{day}` is the day of `starts_again` in UTC, as "1 January"; `{cap}` and `{used}` are `extra.cap` and `extra.used` written as the amount of "This month so far" is.

| Row | Case | Value | Hint |
| --- | --- | --- | --- |
| Monthly usage | `no_budget` | None | Your plan includes your hub, and no monthly usage for compute, VPN exits or AI inference. |
| Monthly usage | `paused` | All used | Just-in-time use, such as compute, is paused until {day}. Your hub keeps running. With extra use on, then: You have reached your cap of extra use, {cap}. To go on now, raise the cap in your account. With it off, then: To go on now, turn on extra use in your account. |
| Monthly usage | `extra` | All used | Your monthly usage is used up. Extra use is on: {used} so far this month, up to {cap}. |
| Monthly usage | `open`, `warning` 80 | {n}% used | At 100%, just-in-time use, such as compute, pauses until {day}, unless extra use is on. Your hub keeps running. |
| Monthly usage | `open` | {n}% used, or Less than 1% used at 0 | Your hub is included in your plan. Your monthly usage is for what you turn on, such as compute, and starts again on {day}. |
| Monthly usage | Not available | Not available just now | No hint |
| Extra use | `extra.on` | On, up to {cap} a month | This month so far: {used}. It goes on your monthly invoice, with your plan. |
| Extra use | not `extra.on` | Off | Extra use costs more than your monthly usage. It goes on your monthly invoice, with your plan. Your hub keeps running either way. |

`{n}` is `used_percent`; at 100 or above the value is "All used" in every state. "Open account" stays the one place to change the monthly usage and extra use: the client changes nothing.

`anima billing` gives each row of this section as one row of text, the value and the hint joined as two sentences. The MCP tool gives `monthlyUsage`, left out with no `budget`: `state` (one of the words of `state`, or `unavailable`), `usedPercent` (not with `no_budget` or `unavailable`), `startsAgain` (`YYYY-MM-DD`, not with `unavailable`), `used` and `note` (the value and the hint of "Monthly usage"; no `note` with `unavailable`), and `extra` (not with `no_budget` or `unavailable`): `on`, `cap`, `used`, `currency`, `words` and `note` (the value and the hint of "Extra use").

The command line (`anima billing`) and its MCP tool read the answer of the site, with the sign-in of the account that the command line holds (R-845), and take the hub of their sign-in to the hub by the same rule as the page. They show the same members as Settings, with the same words. A body without a member that the page uses, or with such a member of another kind, is shown as "Not available just now".

### 2.2 The payment card

The site adds `card` to the body, as it adds `owes`. It has three forms:

| Form | Meaning |
| --- | --- |
| `{ "brand": "visa", "last4": "4242", "exp_month": 4, "exp_year": 2028 }` | A card is on file. `brand` is the word of the payment processor, `last4` the last four digits as a string. `exp_month` (1 to 12) and `exp_year` (four digits) may be missing. The expiry shows only when the site gives both. The site of today gives neither: it reads its own record, not the payment processor. |
| `null` | No card is on file. |
| The member is missing | Not known: a browser at the door, or an older site. Nothing new is shown. |

A `card` of another form is taken as missing. It never makes the rest of the answer unavailable.

A person adds or changes a card at `https://cloud.anima.ing/account/billing`. The card number is typed only on the page of the payment processor that this page opens. The application, the command and the MCP tool never take card data, and no member of this contract holds a card number.

Settings shows the row "Payment method" after "Billing":

| Case | Value | Hint | Link to the page of the card |
| --- | --- | --- | --- |
| A card | {Brand} ending {last4} | Expires {MM/YYYY}. After the end of that month in UTC: Expired {MM/YYYY}. No hint with no month or no year. | Change card |
| `null` | No card | None | Add a card |

`{Brand}` is "Visa", "Mastercard", "American Express" (`amex`), "Discover", "Diners Club" (`diners`), "JCB", "UnionPay", "Cartes Bancaires" or "Card" (`unknown`); another word has a capital first letter and a space for each `_`.

Settings leaves the whole row out in the iPhone and iPad application (the rules of the App Store), with `paid_through` `apple`, and when another account pays for the hub of the page (`paid_by_another`). "Open account" stays.

`anima billing` gives the row "Card": "{Brand} ending {last4}, expires {MM/YYYY}" ("expired" when the month ended before `until`), without the second part with no month or year, or "No card". With no `card` it gives no row. The MCP tool `anima_billing_plan` gives only `cardSaved` (`true` or `false`), left out with no `card`: it gives no part of the card.

## 3. The failures

| Way in | Status | The page shows |
| --- | --- | --- |
| Both | `401` (`sign_in_needed` at the door, `unauthorized` at the site): no session of the door, or no token or an expired one in the application | That the person signs in to the account to see the figures |
| The door | `503` `usage_unavailable`: the pool gives no figures | "Not available just now" |
| The site | `403` `sign_in_method`: a sign-in method that may not open its account | "Not available just now", until the words of Connect GitHub are built |
| The site | `409` `not_ready` (no hub asked for yet, or the pool does not know the account), `502` `cloud_unavailable`, `503` `not_configured` | "Not available just now" |
| Both | Any other status, or no answer in 10 seconds | "Not available just now" |

An error body has the form `{"error": {"code": ...}}`; the client reads only the status. No answer holds a figure of another account or of the server, and no log line holds a figure of this answer (LOG-007).
