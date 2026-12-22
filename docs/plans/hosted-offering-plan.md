---
kind: Plan
state: Approved. R-676 approves OFR-001 to OFR-088 as changed, except OFR-031 to OFR-041, OFR-076 and OFR-077 (hosted AI), which are not approved and wait for OD-OFR4. OFR-089 is approved by R-676 (OD-OFR22). R-676 defines the load of OFR-014 (OD-OFR23), the charge of Pay now (OD-OFR24) and the window of the retries (OD-OFR25), approves OFR-090 and HMD-051 of hosted-mode.md (OD-OFR26), decides what the download holds (OD-OFR27) and where it is offered (OD-OFR28), and approves OFR-091, the public address of a hub (OD-OFR29, changed at 4:24 PM PT), and decides that a free account has one free allowance on the relay, shared by its hosted and self-hosted hubs (OD-OFR30) and by its hub in the application (OD-OFR31), and holds a prefix that its owner gave up for 90 days (OD-OFR32), and sets the rules of a chosen prefix (OD-OFR33) and of an own domain (OD-OFR34), and has the site sign its requests to the pool (OD-OFR36). Paid hubs start as containers on the first pool host, as free hubs are, until a server for virtual machines is rented (OD-OFR37, changed from D to B by R-829 on 2026-12-11; OD-OFR35, OD-OFR38). A new account starts with a cap that the operator set (OD-OFR39). Solo email support aims to reply within two working days (OD-OFR40). A cancel of Solo makes the hub free at once (OD-OFR41), and the unused days of a charge at an upgrade are refunded (OD-OFR42). A deleted account can be undone for 7 days, then its data is deleted (OD-OFR43). Any use of a free hub starts its 60 days again (OD-OFR44), and emails warn 14, 7 and 1 days before the delete (OD-OFR45). The hosted plans launch as a beta with a public status page (OD-OFR46), a Cloudflare Worker with a cron at `https://status.anima.ing` (OD-OFR49, R-901). R-676 approves OFR-092: the automated emails go through a sender of their own from the launch, and Proton Mail stays for the mail that people write; R-829 (2026-12-11) makes that sender Cloudflare Email Service in place of Scaleway (OD-OFR47). The cap counts only the use on top, before tax (OD-OFR48). R-676 decides OD-22 of the design specification: the operator approves the words of the pricing page, and each line goes live only when its promise is true. R-676 confirms OD-HOST-39: a public name for an application only on a paid plan. Its public traffic counts in the relay allowance of the plan (OD-HOST-40). The plan has task rows OF1 to OF18. Tasks OF10, OF14 and OF15 are Done; no other task is started. A task that rests on a hosted AI rule waits for OD-OFR4
evidence: Version 5, 2026-12-18: R-906 replaces the allowance for each resource and the use on top of OFR-042 to OFR-044 with one monthly usage for each plan, and changes OFR-070 to match. It gives every plan one hub size (OFR-010, OFR-011) and drops Pay now, the allowance reset, relay units and AI packs (OFR-085 to OFR-087). Version 4, 2026-12-17: R-901 decides OD-OFR49 (the status page is a Cloudflare Worker with a cron) and records OF15 as Done for the parts that run. Version 3, 2026-12-12: R-877 widens OFR-090 and OF18 to a one-button export of every hosted hub, made as a copy at the press of the button, and removes the exception of OFR-017. Version 2, 2026-12-03, moved to `plans/` with task rows (PLN-018). Version 1, 2026-12-03. R-676 (operator, 2026-12-03: "A: all but AI") approves OFR-001 to OFR-088 as changed, except OFR-031 to OFR-041, OFR-076 and OFR-077 (hosted AI, Sections 5.3 and 5.9), which wait for OD-OFR4. It turns the business decisions of 2026-12-02 (the vault notes "Packaging Research 2026-12-02" and "Pricing") into the work that makes the hosted offering ready to sell, in ten sections. OD-OFR1 to OD-OFR20 and tasks OF1 to OF16 are in it. Row 4.17. R-676 (2026-12-03) decides OD-OFR1 (the proposal serves row 4.17), OD-OFR2 (the inference gateway runs in the private pool service) OD-OFR3 (hosted plans include model access through that gateway) OD-OFR5 (one spending cap for the account) OD-OFR6 (a grace period at the cap, then the stops) OD-OFR15 (the grace period lasts to 102.5% of the cap) OD-OFR16 (use above the allowances stays on the monthly invoice) OD-OFR17 (the automatic upgrade moves free to Solo and Solo to Solo Plus) OD-OFR18 (a reset pays the use so far and starts the meter again) OD-OFR7 (the plan and the size of a hub change in place) OD-OFR8 (a paid hub sleeps when Stripe's retries end) OD-OFR9 (storage, AI and cloud machines stop and keep their data until day 30) OD-OFR10 (a paid hub is backed up each day; a free hub has no backup) and OD-OFR11 (Hetzner Object Storage first, Tigris as the option to move toward). It decides OD-OFR19 (a storage gateway in the pool service) OD-OFR14 (the team hub has the allowances of one Solo hub, shared by the team) OD-OFR12 (files on the person's own machines at launch: bulk-data-placement.md is unparked) OD-OFR13 (form entries go to the store of the account site) OD-OFR20 (bought AI credit is used first and ends 12 months after it was bought) OD-OFR21 (a free hub gets a small capped AI pool once hosted AI is approved) and OD-OFR22 (Solo keeps 14 days of raw samples by default, with a disk guard; OFR-089). HM-D2 of hosted-mode.md: the free usage line is 10 devices with 14 days of history. It names the result of OD-OFR18 "Pay now" and adds a bought allowance reset and bought units beside it (OFR-086, OFR-087).
---

# Plan: the hosted offering and the work to sell it

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

From: the business planning session of 2026-12-02. The operator decided what each hosted plan includes
(the vault note "Packaging Research 2026-12-02"). Then he asked for the work that makes the offering ready,
in sections (operator, 2026-12-02 at 23:57 PST, first-hand in the planning session): "Hosting Plan (coolify
like) with all of the resource / Infrenece Plan (am going to use DeepInfra) / Anima-Cloud work / Stripe set
Up / Marketing Site / You may find more catgoreis add that along while you do".
Version: 3. Date: 2026-12-12. History: version 1 (2026-12-03) was a proposal. Version 3 (2026-12-12) widens OFR-090 and OF18 and removes the exception of OFR-017 (R-877). Version 2 (2026-12-03) moves the document to `plans/` (PLN-018) and sets the column "Waits for" of Section 9 to the state after R-676. The merge of `dev` on 2026-12-03 brings in R-670: free hosted hubs get the relay of Anima.ing with a monthly allowance (Section 1, the plan table and the relay paragraph).
Status: the header of this document holds the state (PLN-020). R-676 (2026-12-03) approves OFR-001 to
OFR-088 as changed, except OFR-031 to OFR-041, OFR-076 and OFR-077, which are not approved and wait for OD-OFR4. Build a task only from its task row (PLN-007).
Map: [work-plan.md](../work-plan.md) row 4.17, the hosted mode and the shared pool (hosting and billing).
OD-OFR1 asks if the offering gets a row of its own.
Identifiers: OFR-001 to OFR-092, OD-OFR1 to OD-OFR48, tasks OF1 to OF18.

**No prices here.** This document holds no price, no cost and no supplier figure (R-434). The vault note
"Pricing" holds them. A size of an allowance is a product limit, and this document gives it where the
operator set it.

## 1. Goal

Sell the hosted plans that the operator decided on 2026-12-02. Before a plan is offered, it must be built,
measured, billed and described. This plan lists that work in ten sections. It names the owner of each
part and the open decisions. Where a different document owns a part, this plan points to it and does
not copy it (PLN-016).

The sections:

1. Hosting: the hub on the pool and all of its resources (Section 5.1).
2. Storage: an S3-compatible bucket for each paid account (Section 5.2).
3. Inference: hosted AI through DeepInfra (Section 5.3).
4. The pool service, `anima-cloud`: measure, bill and cap (Section 5.4).
5. Stripe set-up (Section 5.5).
6. Accounts, Team and Enterprise (Section 5.6).
7. The marketing site (Section 5.7).
8. Self-host (Section 5.8).
9. Legal, tax and supplier terms (Section 5.9).
10. Support and operations (Section 5.10).

## 2. The decisions of 2026-12-02

These are business decisions of the operator, first-hand in the planning session. The vault notes
"Decisions" and "Packaging Research 2026-12-02" hold them with the prices. They approve no requirement of
this repository (PLN-021). A ruling must approve the requirements below.

| Topic | What he decided | His words (PST) |
| --- | --- | --- |
| The usage line of a free hosted hub | Decided on 2026-12-03 (HM-D2, R-676): 10 devices, with history kept for 14 days. | Decision 1, deferred: "lets delay this decison till later" |
| Allowances and use on top | Each paid plan includes allowances. Use above an allowance is billed on top, on the one monthly invoice of the account, up to a monthly cap that the person sets. Solo Plus (one dedicated core, 4 GB) is the one bigger size of Solo. Once hosted AI exists, Solo includes a small AI allowance: a pool of cheap models that slows down above its limit, plus a monthly credit. More AI and cloud machines are billed on top. | Decision 2, option E, 23:32: "yes I agree E is probably the best case but we need to solidfiy our offering rn" |
| Storage | Solo includes S3-compatible storage, and the backups of the hub count in it. More storage is billed on top. A hub can keep its files and backups in the person's own S3-compatible bucket, or on the person's own machines (OD-W9), instead. | Decision 3, 23:37: "D" |
| Team | A Team is a Solo hub for each member plus one team hub. The price is per member plus one price for the team hub. Each member hub has the allowances of Solo. | Decision 4, 23:39: "A" |
| A failed payment on an account with more than one hub | The paid hubs of the account that failed to pay sleep. A member hub, paid for by a team but held in the member's own account, falls back to the rules of a free hub instead. | Decision 5, 23:41: "C, i do like the drop to free" |
| A paid add-on for a self-hosted hub | No paid add-on before the hosted launch. A waitlist toggle "relay and backup for your own hub" on the self-host path measures demand first. | Decision 6, 23:43: "D" |
| Single sign-on and directory sync | Part of Enterprise only, not a Team add-on. The Enterprise quote covers their cost. | Decision 7, 23:48: "I do want to support small teams at first so maybe budle it in with the enterprise and we can make entrpise a little more expensive to match" |
| Suppliers | The supplier of the pool hosts and of cloud compute is not settled and can change. | "the hertzner side and how we get the cloud compute is not settled and can change we are just trying to figure out the client offering" |
| Inference provider | Hosted AI uses DeepInfra. | 23:57: "am going to use DeepInfra" |

The decisions of 2026-11-16 and 2026-11-17 stay: hosted is the default first run (HM-R1), the pool (HM-R4),
a free hub sleeps (HM-R6), Apple Pay and Google Pay (HM-R7), no staff access (HM-R8), WorkOS AuthKit (HM-R9),
and one Stripe invoice for each account each month, made by the pool service.

## 3. What exists on 2026-12-03

Read at: anima `origin/dev` `1c8b55381`; the pool service `anima-cloud` `main` `be3dd6e`; the account site
`anima-site` `main` `7d51d2a`. The two private repositories were read only.

| Part | Built | Not built | Owner |
| --- | --- | --- | --- |
| Sign-in and account | WorkOS AuthKit sign-in (email, GitHub, Google, Apple); the account page; a card saved in setup mode | Team, organizations, SSO for customers | `anima-site`; HMD-032 to HMD-036 |
| A hub for each account | One pool host. Each hub is an Incus system container with one size (Solo) and one of two plans (free, solo). Make, read, sleep, wake and delete. A protected release workflow updates the hosted fleet after a canary (R-541). | A second size; a change of size or plan in place; a move of a hub to a different host | `anima-cloud`; HMD-011 to HMD-016 |
| Measurement | Running and asleep seconds of each hub, by account, size and plan, in an append-only log. Disk used is shown, not billed. | Storage, relayed bytes, AI and cloud machine hours. The copy of the log off the host (private T17). | `anima-cloud` |
| The invoice | One invoice for each account and period, with Stripe Tax on, tested against fakes | Never sent to Stripe (private T15). Stripe is in its sandbox. No line for use on top. No cap. | `anima-cloud`; `anima-site` |
| A failed payment | The site answers 402 and sends sleep for a past-due account (HUB-D2). Tested against fakes. | Warning emails and the delete job of R-159 (e) (private HUB-T4 to HUB-T6). No state "suspended". | `anima-site`; `anima-cloud` |
| The relay of a hosted hub | Approved for paid hubs (R-454, HMD-075 to HMD-087). R-670 adds free hosted hubs (R-672 approves its texts); they move once the relay counts and slows each hub (HM-T66, HM-T67). | All of it: HM-T43 to HM-T54 and private T40 to T44. No count of relayed bytes for each account. | [hosted-mode.md](../proposals/hosted-mode.md) Section 6.13 |
| Backups of a hosted hub | Snapshots during a release only | The backup of HMD-014 | `anima-cloud` |
| S3-compatible storage | Nothing | All of it | This plan |
| Hosted AI | Nothing. Until R-676 (OD-OFR3), [ai-direction.md](../proposals/ai-direction.md) said that Anima does not sell tokens. | All of it | This plan |
| Hosted applications | Stage 2 parts on `dev`: Storage and Machines screens, the Catalogue as a list, the overview, the managed Compose apply. On branches for the train: `hosted/h60-catalogue-install`, `hosted/h6-remove`, `hosted/h32-applications-install` (part 2), `hosted/h33-bundle-applications`. | Stage 3, the parts that Coolify and Dokploy have | [hosted-applications-plan.md](../plans/hosted-applications-plan.md), [hosted-applications-stage-2.md](../proposals/hosted-applications-stage-2.md) |
| Cloud machines | No rented workload capacity verified | R-NEW-owncloud covers the customer's own accounts at six providers (CVM-030). R-676 places metered hours under the shared account cap (CVM-029). Neither ruling supplies workload capacity. Anima-supplied capacity (CVM-015) still needs approval. Fixed mode remains open. See the [Hosting roadmap](hosted-applications-plan.md#hosting-platform-roadmap). | [cloud-machines.md](../proposals/cloud-machines.md) |
| The marketing site | The home page with Sign up and Install | A pricing page (SITE-012, OD-22), legal pages, an Enterprise contact form, the waitlist toggle | Design specification Section 3.12; `anima-site` |

### Workload eligibility review (2026-12-13)

The [Hosting comparison](hosted-applications-plan.md#phase-1-acceptance) reuses OFR-042 and
OFR-043. Keep hosted Hub entitlement, an existing customer-paid machine and a new metered build
distinct. A Hub subscription cannot establish spare compute or grant spending authority. Show the
payer, time limit, region, allowed transfers, maximum customer charge and possible retained resources
before approval. A stopped machine can still cost money. Verify release and reconcile usage against
one account total. Keep the existing account rules for grace and automatic billing. The disposable
pilot model reserves neither grace nor automatic increases. No pilot, paid overflow or change to
account settings is approved by this review.

The operator limited new managed compute to internal evaluation (2026-12-13). Model a customer
ceiling separately from Anima's exposure to excess supplier costs. Uncertain cleanup blocks new
allocations. For the first customer-account review, select an existing enrolled machine and account
explicitly. The owner pays the provider directly. This review adds no provisioning or deletion rights
and leaves existing customer workflows unchanged.

## 4. The plans and their resources

- **OFR-001.** The hosted offering must have these plans: Free hosted, Solo, Solo Plus, Team and Enterprise. Self-host is free and is not a hosted plan.
- **OFR-002.** Each plan must give the resources of the table below, and no other. A resource that a plan does not give must not be on for that plan.
- **OFR-003.** Each resource that a plan limits must be measured for each account before the plan is sold. If a resource is not measured, the plan must not promise a size for it.

| Resource | Free hosted | Solo | Solo Plus | Team | Enterprise | Measured on 2026-12-03 |
| --- | --- | --- | --- | --- | --- | --- |
| Hub slice | The free slice; the hub sleeps (HMD-024) | The Solo slice of [shared-pool-hosting.md](../proposals/shared-pool-hosting.md) Section 5 | The Solo slice, with more monthly usage (R-906) | A Solo hub for each member; one team hub of the Solo Plus size, with the allowances of one Solo hub that the team shares (OD-OFR14) | By contract | Running and asleep time; disk shown only |
| Always on | No | Yes (HMD-029) | Yes | Yes | Yes | Yes |
| Relay | The shared public relays until the relay counts each hub; then the Anima.ing relay up to a monthly allowance, then slower (R-670, HM-D34) | The Anima.ing relay, 500 GB of relayed traffic a month, then slower; never billed on top | As Solo | As Solo, for each hub | By contract | No |
| Backups | None (OD-OFR10) | Daily, counted in the storage | As Solo | As Solo, for each hub | By contract | No |
| S3-compatible storage | None | 50 GB, backups included (proposed, to test); more on top | As Solo | As Solo, for each member hub and for the team hub (OD-OFR14) | By contract | No |
| AI allowance | Once hosted AI is approved: a small capped pool of cheap models that slows down at its cap and never bills (OD-OFR21) | Once hosted AI exists: the cheap-model pool, slower above its limit, plus a monthly credit. Sizes not set. | As Solo | As Solo, for each member hub and for the team hub (OD-OFR14) | By contract | No |
| Public address of the hub | The identifier of the hub, then `.hub.anima.ing` (OD-OFR29) | As Free, or a prefix that the person chooses, or the person's own domain (OD-OFR29) | As Solo | As Solo, for each hub | As Solo | No |
| More AI | No | Credit on top, or the person's own key | As Solo | As Solo | By contract | No |
| Cloud machines | No | On top ([cloud-machines.md](../proposals/cloud-machines.md)) | As Solo | As Solo | By contract | No |
| Hosted applications | On the person's machines (HOST-011) | As Free | As Free | As Free | As Free | Not applicable |
| Public names for applications | No (OD-HOST-39) | Yes (OD-HOST-39) | Yes | Yes | Yes | Not applicable |
| Spending cap | Not applicable | Yes (OFR-042) | Yes | Yes, set by the team owner | By contract | No |
| Support | The documentation | Email | Email | Email | A support contract; staff access only with opt-in (HMD-031) | Not applicable |
| Single sign-on and directory sync | No | No | No | No | Yes (WorkOS) | Not applicable |

## 5. The work, in sections

### 5.1 Hosting: the hub on the pool and all of its resources

The operator called this part "coolify like". In this repository the hosted hub manages applications; it
does not run them. HOST-011 says that applications run on the person's own machines through the daemon,
never in the container of the hosted hub. A person with no machine of their own runs applications on a
cloud machine (Section 5.4 and [cloud-machines.md](../proposals/cloud-machines.md)). The parts that Coolify and Dokploy
have (a reverse proxy, domains and certificates, deployment from git, databases) are stage 3 of
[hosted-applications-stage-2.md](../proposals/hosted-applications-stage-2.md). This plan does not copy them.

**The hub on the pool.**

- **OFR-010.** The pool must offer one hub size for every plan (R-906). Solo Plus is the same hub as Solo with more monthly usage (OFR-042). A hub is itself a usage product: an account may run several hubs, in several regions, and scale them out. The first hub is included in the plan; each further hub counts in the monthly usage as a just-in-time use does, and has no price of its own. Once the monthly usage and the cap are both used up, each further hub must sleep until the month starts again, or until the person turns on extra use or raises the cap; the first hub must keep running, and nothing may be deleted (R-906, answer 15).
- **OFR-011.** A change between Solo and Solo Plus must change only the monthly usage (R-906). The hub, its data, its keys and its address must not change, and the hub must not restart for it.
- **OFR-012.** A hub must change between the free and the paid plans with its data, its devices and its account (OD-OFR7). While paid hubs are containers on the first pool host (OD-OFR37, changed to B by R-829 on 2026-12-11), free and paid hubs run on the same server, and the change is in place, with no move. When paid hubs run on a server of their own, the change must move the hub to the server of its new plan: the hub must be offline for some minutes, and it must keep its data and the devices that it knows (HMD-029; operator, 2026-12-04: "a"). The move must start at once; when it fails, the old hub must keep running (private AC-D59). Before such a move, the site must tell the person that the hub restarts on another server, in which country, that it is offline for some minutes, and that its data and devices stay the same (private AC-D62). The usage log must record the effective time of each change.
- **OFR-013.** The pool must measure the CPU, memory and disk of each hub against its slice. It must send the figures to the hub, for the card of HMD-017, and to the usage record of the account. The prompts of [shared-pool-hosting.md](../proposals/shared-pool-hosting.md) Section 3 use them.
- **OFR-014.** A busy hub must get an offer of Solo Plus. The load of a hub must never be billed on top. A Solo hub is busy, and
  its load stays high (OD-OFR17), when on 7 days in a row its disk is above 80% of its slice, or its average processor or
  memory use of the day is above 80% of its slice (OD-OFR23). The measures are those of OFR-013.

**The relay.** HMD-075 to HMD-087 are approved and own the relay (R-454). R-670 gives free hosted hubs
the relay too, with a monthly allowance, once the relay counts and slows each hub (R-672). This plan adds the count.

- **OFR-015.** The relay must count the relayed bytes of each hub in each month. The bytes of the public names of the applications of a paid hub count in the same allowance (OD-HOST-40). Above the allowance of OFR-002, the relay must slow the relayed traffic of that hub. It must not bill it and must not cut it off. A free account must have one free allowance on the relay, shared by its free hosted hub, each self-hosted hub that is registered to it and the free hub in the application of a person who signed in to it, so the relay must add the bytes of these hubs together (OD-OFR30, OD-OFR31). More hubs must not give more free relay.

**Backups.**

- **OFR-016.** The pool must back up each paid hub each day into the storage of its account (Section 5.2). The backup counts in the included storage.
- **OFR-017.** A backup must be encrypted before it leaves the host. Staff must not read it (HM-R8). The pool's key store holds
  one backup key for each hub, and only the restore job reads it (OD-OFR10). No backup key is given to the owner: the
  export of OFR-090 is a copy made at the press of the button, not a backup (R-877). The backup holds the database of the hub, its
  `vault.key` and its folder `data-keys/` (the sealing keys of the vault contract, Section 1), sealed together with that
  backup key. The restore job puts all three back. The key store does not hold `vault.key` or the sealing keys
  (R-676, 2026-12-03: "A: in the backup").
- **OFR-018.** The operator must restore one hub from its backup on a different host each month, and record the time it took.

**Hosted applications and public names.**

- **OFR-019.** The site and the application must describe hosted applications as applications that the hub manages on the person's own machines or cloud machines. They must not say that the hosted hub runs them.
- **OFR-020.** OD-HOST-39 (a public name on a free hosted hub) and OD-HOST-40 (public-traffic limits for each plan) must be decided before the pricing page. This proposal recommends: public names on paid plans only, and one traffic allowance, the relay allowance of OFR-002. OD-HOST-39 is decided: public names on paid plans only, and OD-HOST-40: their traffic counts in the relay allowance, and the connection limits come from a load test (R-676, 2026-12-03).

**What the launch needs from Hosting.** These are owned by other documents:

- The isolation of paid hubs: paid hubs start as system containers on the first pool host in Hillsboro, beside the free hubs,
  until a server for virtual machines is rented (OD-OFR37, changed from D to B by R-829 on 2026-12-11; private
  AC-D1). Until then, the risk of the shared kernel that OD-OFR35 accepts for free hubs is accepted for paid hubs too.
  Stronger isolation, containers sandboxed with gVisor or a virtual machine for each paid hub on the AX42 in Falkenstein,
  Germany, waits until the number of customers justifies it. When paid hubs move to a server of their own, browsers reach
  them through the one door in Hillsboro, over a private WireGuard link between the two servers, and the pool service drives
  them over the same link; the relay needs no link, because each hub connects out to it (OD-OFR38). Whether the relay also
  gets a place in the EU is not decided.
- Signed requests from the site to the pool before the first paying customer: an HMAC over the method, the path, a timestamp, a
  request ID and the body, refused when older than 5 minutes or seen before; the bearer token stays (OD-OFR36, private AC-D2).
- The load test: devices for each slice, and the cost and start time of a sleeping hub (HM-D8, [shared-pool-hosting.md](../proposals/shared-pool-hosting.md)).
- The region of the first pool host (HM-D5).
- The four hosted-applications branches on the merge train (Section 3).
- The review of security. R-159 (b) chose no review for the pool. R-239 asks for a review before other persons use the hosted web hub. The launch must say which applies.

- **OFR-089.** A Solo hub must keep its raw metric samples and heartbeats for 14 days by default (OD-OFR22). The person
  may choose a longer period, up to what the disk of the hub holds. Each hosted hub of a paid plan must have a disk guard:
  at 80% of its disk the app and email warn; before the disk is full, the hub deletes the oldest raw samples first, and
  never stops its database for a full disk. R-676 approves it (OD-OFR22, 2026-12-03). The load test of
  2026-12-03 ([hub-load-test-2026-12-03.md](../research/hosting/hub-load-test-2026-12-03.md), Section 11.3) gives
  the reason: with 30 days of raw samples, a Solo hub fills its 20 GB at about 35 devices.
- **OFR-091.** The public address of a hosted hub must be its identifier, then `.hub.anima.ing`. On Solo, the person must
  be able to change that prefix, or use their own domain in its place (OD-OFR29). A prefix that the person gave up, by a
  change or because the hub stops using it, must be held for 90 days: its old address must forward to the current address
  of the hub, and no other hub may take it. After the 90 days, any hub may take it (OD-OFR32). A prefix that the person chooses
  must hold 3 to 20 lowercase letters, digits and single hyphens, with no hyphen at the start or the end, and the site must
  refuse a prefix that the door could take for the identifier of a hub. The site must refuse the names of Anima.ing (such as
  `www`, `api`, `admin`, `cloud`, `status`, `support`, `mail`, `docs`, `account` and `billing`), each prefix that starts with
  `anima`, and the words of a list of well-known brands and offensive words. The first hub that asks for a free prefix gets
  it (OD-OFR33). An own domain must be a subdomain, such as `hub.example.com`, not a bare domain. The person must add a
  `CNAME` record to the address of the hub and a `TXT` record with a token that the site gives, and must keep both. The
  service must check both before it uses the domain and then each day; when one is gone, the hub must stop using the
  domain, and the site must tell the person by email. The door must get the certificate of the domain from Let's Encrypt
  after the first check passes (OD-OFR34).

### 5.2 Storage: an S3-compatible bucket for each paid account

- **OFR-021.** Each paid hub must get S3-compatible storage with an included size. The size for Solo is 50 GB, a proposal to test. The backups of OFR-016 count in it.
- **OFR-022.** Storage above the included size must be billed on top, by the GB-month, under the cap of OFR-042.
- **OFR-023.** The storage must use the S3 API only, so that the supplier can change. The supplier must meet the supplier rule of the business plan. Hetzner Object Storage is first, and Tigris is the option to move toward (OD-OFR11).
- **OFR-024.** Each account must have its own prefix in shared buckets at the supplier, with keys that the storage gateway makes and that reach that prefix only. Only the gateway holds the key of the supplier (the private pool plan AC-OF5; operator, 2026-12-03: "A: folder per account"). One account must never read the storage of a different account.
- **OFR-025.** The person must be able to make and revoke access keys from the hub. The hub must show a secret key one time only and must not log it (LOG-007).
- **OFR-026.** Public links must be off by default. Reads and egress must have a limit for each account, so that the storage is not a public file host.
- **OFR-027.** The pool must measure the stored bytes of each account each day, and record the GB-months of each month.
- **OFR-028.** A hub must be able to keep its files and backups in the person's own S3-compatible bucket instead. Then the hub must not use Anima.ing storage, and nothing is billed for storage.
- **OFR-029.** Staff must not read stored files (HM-R8). The data must be encrypted at rest. Hetzner Object Storage does not do this by default, so the storage gateway of OFR-088 encrypts it (OD-OFR19). Sealing on the person's side follows STO-002 of [bulk-data-placement.md](../plans/bulk-data-placement-plan.md), which OD-OFR12 unparked.
- **OFR-030.** When an account is deleted, its storage must be deleted with its hub. When a payment fails, the storage follows OD-OFR9. When the person deletes the account, its hubs must stop at once, nothing more must be billed, and the site must send an email with a link that undoes the delete; 7 days after the delete, the hubs, the storage, the backups and the key of each hub must be deleted (OD-OFR43).
- **OFR-088.** The pool service must put a storage gateway between the hubs and the supplier (OD-OFR19). The gateway must give each account its own S3 keys (OFR-025), check each request against the bucket or prefix of that account (OFR-024), measure the use of each account (OFR-027) and encrypt the data before it reaches the supplier (OFR-029). Only the gateway holds the key of the supplier. A move to a different supplier must not change the keys or the address that the person uses (OFR-023).

CVM-017 (a storage add-on for cloud machines) must use this storage, not a second store.

### 5.3 Inference: hosted AI through DeepInfra

Not approved: OFR-031 to OFR-041 wait for OD-OFR4 and the reply of DeepInfra (task OF13). R-676 approves the
other sections.

Facts read on 2026-12-02 (DeepInfra documentation and terms; not legal advice):

- The API is OpenAI-compatible: chat completions, the Responses API and embeddings. Each answer gives token counts. No answer gives a cost.
- Keys are bearer tokens. A monthly spending limit for each key can be set in the dashboard only. A scoped token can limit models and spend, but DeepInfra reports no usage for it.
- The limit is 200 concurrent requests for each model and each provider account.
- Standard inference keeps prompts and answers in memory only. The data of Anthropic and Google models goes to those companies under their own policies.
- The terms forbid the resale of the service "except as expressly permitted" by the agreement or a service order (Section 11(a)(viii)). One user who causes a risk can get the whole account suspended (Section 15(g)).
- The subprocessor page (updated 2024-09-06) names Amazon Web Services and Google Cloud Platform for infrastructure. OD-OFR4 asks what that means for the supplier rule.

**Requirements.**

- **OFR-031.** Not approved (OD-OFR4). Hosted AI must use one provider, DeepInfra, through its OpenAI-compatible API. A second provider needs a new decision.
- **OFR-032.** Not approved (OD-OFR4). An Anima.ing inference gateway must hold the provider key. No hub, no computer and no person may get the provider key or a provider token. OD-OFR2 asks where the gateway runs.
- **OFR-033.** Not approved (OD-OFR4). Each account must get one gateway token. The model gateway of the hub (MGW-001 to MGW-018 of [extensions-plan.md](../plans/extensions-plan.md)) must treat the Anima.ing gateway as one OpenAI-compatible provider. OD-E33 is decided (R-705: the hub keeps a route for cloud models).
- **OFR-034.** Not approved (OD-OFR4). The gateway must offer an allow-list of pinned model identifiers, each with its context size, tool support and output limit. Models whose data goes to a third party under its own policy must not be on the list.
- **OFR-035.** Not approved (OD-OFR4). The gateway must record each request: account, model, input tokens, cached input tokens, output tokens and time. It must take the counts from the `usage` field of the answer. It must price them from a dated price table that the private repositories hold.
- **OFR-036.** Not approved (OD-OFR4). Each month the pool must compare its totals with the usage report of the provider. A difference above a set limit must alert the operator.
- **OFR-037.** Not approved (OD-OFR4). The allowance of OFR-002 has two parts. The cheap-model pool has a monthly token budget; above it, the gateway slows the account down and does not stop it. The monthly credit pays for other models.
- **OFR-038.** Not approved (OD-OFR4). Above the credit, AI is billed on top until the cap of OFR-042. At the cap, the gateway must refuse a paid request with status 429 (MGW-011) and point to the cheap-model pool.
- **OFR-039.** Not approved (OD-OFR4). Before a request, the gateway must check the cap for the largest possible cost of that request (the full output limit).
- **OFR-040.** Not approved (OD-OFR4). One account must not use all of the concurrency of the provider. The gateway must have a limit of concurrent requests for each account and a fair queue. Background work must use the cheaper and slower tier of the provider.
- **OFR-041.** Not approved (OD-OFR4). The gateway must not store a prompt or an answer. Its logs must hold counts only (LOG-007). A person's own key is a secret of the hub; requests with it do not pass the meter.

Hosted AI must use a provider account of its own, apart from the operator's own use.
Before the first hosted request, the operator must get from DeepInfra a service order that permits the use
in a product. Section 5.9 lists this.

**What hosted AI changes in other documents** (Section 7 gives the table): the line "Anima does not sell
tokens" of [ai-direction.md](../proposals/ai-direction.md) (OD-OFR3); THR-244 of [agent-threads.md](../proposals/agent-threads.md)
(no bundled-model bar until Anima.ing sells model access); HMD-088 (bundled model access "if or when");
MGW-014, which expects a cost from the provider.

### 5.4 The pool service: measure, bill and cap

The private plan of the pool service owns this build and its tasks. This section gives the requirements
of the offering. The prices are in the private repositories and in the vault note "Pricing".

- **OFR-042.** Each plan must include one monthly usage (R-906). The plan includes one hub, which takes none of it; each further hub of the account counts in it as a just-in-time use. The services added to the hub, compute, VPN exits and the AI that Anima.ing provides all count in it. The person sees it only as a percentage, and each part shows the share it uses, such as "uses 20% of your monthly usage". An added service that is always on takes a fixed share; a just-in-time use takes what it costs. The budget of each plan, the share of each service and the cost of each product are kept outside this repository (R-434). The app and email must warn at 80% and at 100%. At 100%, just-in-time use must pause until the next month starts, and the hub and the services that are always on keep running, unless the person turned on extra use. The pause itself must offer to turn extra use on, with the cap, right there. With extra use on, use goes on up to a monthly cap that the person sets, and the extra use is billed, at a price clearly above the plan's own use; the margin is made there, and the plan is the deal (R-906). A new account must start with the cap that the operator set (OD-OFR39; the amount is kept outside this repository, R-434), which is also what the cap shows when extra use is first offered, and the person must be able to change it. The cap counts only the extra use, before tax; the price of the plan and tax are outside it (OD-OFR48). A cloud machine in the fixed mode of CVM-029 of [cloud-machines.md](../proposals/cloud-machines.md) is outside the monthly usage. The relay stays outside it (OFR-015).
- **OFR-085.** Dropped by R-906 (answer 11). There is no Pay now: at the cap, the person raises the cap to go on, and extra use is charged on the monthly invoice (OFR-042). The cap stays a monthly ceiling.
- **OFR-086.** Dropped by R-906 (answer 12). There is no allowance reset: past 100%, extra use up to the cap is the one way to get more (OFR-042).
- **OFR-087.** Dropped by R-906 (answer 13). There are no relay units and no AI packs: AI runs on the monthly usage and extra use (OFR-042), and a relay above its allowance stays slowed and is never billed (OFR-015).
- **OFR-043.** The usage record must have these kinds: hub time (built), storage GB-months, relayed bytes (for the relay allowance only, never billed), and the cost of each just-in-time use: compute, VPN exits and AI. The monthly usage of OFR-042 counts each in units of one fixed value (R-906).
- **OFR-044.** The invoice of each month must hold the plan fee of each hub, the extra use above the monthly usage of OFR-042 as one line, and the storage above the included size (OFR-022), on one Stripe invoice for the account (decided 2026-11-17; R-906).
- **OFR-045.** The pool service must know these plans: free, Solo and Solo Plus (monthly and yearly; private AC-D26), a Team member hub, a team hub and Enterprise.
- **OFR-046.** The owner account of a team must pay for the member hubs and the team hub. Each member hub must stay in the member's own account.
- **OFR-047.** When a payment fails, the paid hubs of the account that pays must sleep. A member hub paid by that account must fall back to the rules of a free hub (HMD-024, HMD-021) and must not be deleted under R-159 (e).
- **OFR-048.** A hub that sleeps for a failed payment must have a state of its own, apart from the sleep of a free hub, so that its charge can differ (private AC-C-D1).
- **OFR-049.** The free allowance must not be a Stripe coupon. It must come off in the pricing step, as private AC-D18 says for a later allowance.

The private plan already holds, and the launch needs: the first invoice in the Stripe sandbox (T15), the
copy of the usage log off the host (T17), signed requests (AC-D2), the isolation choice (AC-D1), the
yearly plan (AC-D26), and the relay tasks T40 to T44.

### 5.5 Stripe set-up

The private site plan owns the Stripe account, the card, the Customer Portal and the webhook. The private
pool plan owns the invoice. This section gives the requirements of the offering.

- **OFR-050.** The live Stripe account must have Stripe Tax on. The operator decides the tax registrations with the accountant before the first live charge.
- **OFR-051.** Stripe must have one product for each plan and for each kind of use on top. The prices are set from the vault note "Pricing". They must be in Stripe and in the private repositories only.
- **OFR-052.** The person must choose a plan and a period on `cloud.anima.ing`, and agree to the price, before the hub changes (HUB-C1). A saved card alone must not change a plan.
- **OFR-053.** The checkout must offer Apple Pay and Google Pay (HMD-030). Each domain that shows a wallet button must be registered with Stripe.
- **OFR-054.** The live Customer Portal must let the person change the card and read invoices. The person must be able to cancel Solo at any time on the plan page of the site, because the site makes no Stripe subscription that the portal could cancel (operator, 2026-12-03: "A: plan page"). A change of plan must go through the site, so that the pool changes the hub. When the person cancels Solo, the hub must fall back to the free plan at once, with its data (OD-OFR7; on the free server, OD-OFR37): the charge of Solo must stop at that moment; the files in storage must become read-only, be kept for 30 days for download and then be deleted, as after a failed payment (OD-OFR9); the backups must stop; an own domain must stop; and a chosen prefix must be held for 90 days (OD-OFR32) (OD-OFR41). When the person cancels in the month of the upgrade, the site must refund the unused days of the charge at the upgrade (private AC-D25) to the card, pro rata by day, at the cancel (OD-OFR42). Not decided: a hub whose data is larger than the disk of a free hub.
- **OFR-055.** The live webhook must check the Stripe signature. Before launch, one signed live event of each kind that the site uses must be received and recorded.
- **OFR-056.** When a payment fails, the site must send warning emails on days 1, 14 and 27 after the first failed payment, and send the delete on day 30 (R-159 (e); private HUB-T4 to HUB-T6). The paid hubs sleep when Stripe's retries end (OD-OFR8). The retries run for 2 weeks, up to 8 tries (OD-OFR25), so a paid hub sleeps on about day 14 and is deleted on day 30.
- **OFR-090.** The owner of each hosted hub, free or paid, must be able to download a full export of the hub at any time,
  at no charge, with one button on the account page of the site, after a fresh sign-in (R-877, OD-OFR28). This
  includes a paid hub that sleeps for a failed payment, until the delete of day 30 (HMD-051, OD-OFR26). The export is a
  whole-hub copy, and a self-hosted hub must restore it with a restore command (OD-OFR27). The export must stay available
  for at least 30 days after a contract ends to move. The emails of days 14 and 27 of OFR-056 link to it (OD-OFR28). The
  pool makes the export at the press of the button: it stops the hub, makes a copy of its whole root with the command
  of ROL-054 of the update plan, starts the hub again and gives a short-lived link. The copy is deleted 7 days after it
  is made, and a new press makes a new one (private AC-D84). The export uses no backup and no backup key. The export must work before the Terms of the account site go live.
- **OFR-057.** A refund or a credit must be made by the operator only, outside the key of the pool service, which may write invoices and invoice items only.
- **OFR-058.** The move from the sandbox to live must keep each hub and set it to the live customer of the same account (R-159 (f)).

### 5.6 Accounts, Team and Enterprise

- **OFR-059.** A team must be one WorkOS organization. Its owner must invite members by email. Each member must sign in with an account of their own (HMD-038).
- **OFR-060.** The roles are owner, admin and member (MBR-001 to MBR-006 of [one-click-plan.md](../plans/one-click/one-click-plan.md)). MBR-002, a password for each member, conflicts with HMD-038. Section 7 gives the conflict.
- **OFR-061.** The application must show the member hub and the team hub side by side. This needs an application that connects to more than one hub; it is not built.
- **OFR-062.** Enterprise must offer single sign-on (SAML or OpenID Connect) and directory sync (SCIM) through WorkOS. The customer's admin must set them up through the WorkOS admin portal.
- **OFR-063.** Enterprise is sold by contract. The site must offer a contact form (OFR-072). Staff access to a hub needs the support tier and the customer's opt-in (HMD-031).

### 5.7 The marketing site

The design specification Section 3.12 owns `www.anima.ing` (SITE-001 to SITE-012). SITE-012 and OD-22 say
that the site says nothing about the paid hosted option until the operator approves the words. The operator
approved the words of the pricing page on 2026-12-03 (OD-22); they hold prices, so they are kept outside this
repository (R-434). The private site plan owns the code.

- **OFR-064.** The site must have a pricing page. It must show Free hosted, Solo (monthly and yearly), Solo Plus, Team, Enterprise and Self-host, with what each includes (Section 4), the use on top and the cap. A plan that cannot be bought yet must say "Later".
- **OFR-065.** The pricing page, the FAQ data, `llms.txt` and `llms-full.txt` must read the plans from one file, so that they agree.
- **OFR-066.** The site must link the pricing page from the header and the footer. The documentation must link to it (UDOC-020).
- **OFR-067.** The site must have these pages before the first paid hub: Terms, Privacy, Acceptable use, Refunds and a DMCA contact. The footer must give the legal name of the company.
- **OFR-068.** The Terms must give the deletion of a past-due paid hub after 30 days (R-159 (e)), the deletion of a free hub after 60 days with no sign-in (R-164), the cap, the refund rule and the rules of use of hosted AI.
- **OFR-069.** The Privacy page must name each supplier that processes customer data: the AI provider, the sign-in provider, the payment provider, the storage supplier, the email supplier (OD-OFR47) and the host of the pool.
- **OFR-070.** The account page must show the plan, how much of the monthly usage of OFR-042 is used, as a percentage and a bar, the share each part uses, the day it starts again, the setting of extra use with its cap, and the invoices (R-906). The line "Add a card to run hubs in the cloud" must change, because a free hub needs no card (HUB-D1).
- **OFR-071.** The self-host path must have one waitlist toggle: "relay and backup for your own hub". It must record the account or an email address, and show the count to the operator only.
- **OFR-072.** The Enterprise card must open a contact form. Each entry must reach the operator (OD-OFR13). The entries of this form and of the waitlist toggle must go to the store of the account site, and each Enterprise entry must also send an email to the operator. No form service of a third party is used.

### 5.8 Self-host

- **OFR-073.** A self-hosted hub must be able to keep its backups and files in the person's own S3-compatible bucket (OFR-028). FND-013 of [coordinator-standby.md](../proposals/coordinator-standby.md) proposes the backup screen.
- **OFR-074.** No paid add-on for a self-hosted hub may be sold before the hosted launch. The waitlist toggle of OFR-071 measures demand.
- **OFR-075.** The documentation must give the steps to run a relay of one's own (HMD-086).

### 5.9 Legal, tax and supplier terms

Nothing here is legal or tax advice. These are questions for counsel, the accountant and the suppliers.

- **OFR-076.** Not approved (OD-OFR4). Before the first hosted AI request, the operator must have DeepInfra's written permission (a service order) to use its service in Anima.ing's product, or counsel's view that the terms permit it.
- **OFR-077.** Not approved (OD-OFR4). Anima.ing's acceptable-use rules must include the rules that DeepInfra puts on its users (Sections 11(a), 11(b) and 20(e) of its terms) and the licences of the models offered.
- **OFR-078.** Before storage is sold, Anima.ing must have a DMCA agent and a procedure for a notice about stored content.
- **OFR-079.** The operator must confirm with each supplier that its terms permit hosting for customers: the pool host, the storage supplier and the AI provider.

The accountant answers where the tax registrations are needed, and if the hosted plans are taxable in
California from 2027 (the vault note "Payments").

### 5.10 Support and operations

- **OFR-080.** Solo, Solo Plus and Team must have one email address for support, with a published response target. For Solo the target is a reply within two working days, published as an aim and not as a guarantee (OD-OFR40). The targets of Solo Plus and Team are not set.
- **OFR-081.** A status page must show the state of the pool, the relay, the inference gateway and the account site. It must be public from the launch. The site and the pricing page must call the hosted plans a beta, with no service level, until the monthly restore on a different host runs (OFR-018) and paid hubs have a second server (OD-OFR46). The page is a Cloudflare Worker with a cron at `https://status.anima.ing`, away from the pool host and the site that it watches (OD-OFR49).
- **OFR-082.** The operator must be able to stop, for one account, the AI, the public reads of storage and the relay. Each stop must write to the audit log of the pool.
- **OFR-083.** When a pool host fails, each affected account must get a notice, and the hubs must be restored on a different host from their backups (OFR-016).
- **OFR-084.** A free hosted hub must have a sign-up limit that needs no card, so that one person cannot make many free hubs (HMD-020).
- **OFR-092.** The account site and the pool service must send their automated emails through Cloudflare Email Service (Email Sending) from the launch (OD-OFR47; R-829, 2026-12-11, in place of Scaleway Transactional Email): the warnings at the cap, the emails of a failed payment (OFR-056), the warnings before a free hub is deleted (OD-OFR45) and the link that undoes the delete of an account (OFR-030). The emails must come from an address of their own on `anima.ing` or on a subdomain of it, signed with DKIM, and the SPF record of the sending domain must name Cloudflare; the mail records of Proton on `anima.ing` must keep working. The sending address is not decided: a subdomain such as `notify.anima.ing`, which leaves the records of Proton on `anima.ing` as they are, is proposed. The site must record each bounce that Cloudflare reports, so that a warning that did not arrive is seen. Proton Mail stays for the mail that people write, support included (OFR-080).

The capacity check of private AC-C4 (the use of the hosts against the purchase of the next host) must run
before each new group of customers.

## 6. Order of work

A stage can be sold when each item of its list is done and checked.

1. **Free hosted and Solo, monthly.** Plan change with a move between the servers (OFR-012). Daily backups and a restore drill (OFR-016 to OFR-018). The relay with its count (OFR-015, HM-T43 to HM-T54). Storage (OFR-021 to OFR-030, OFR-088). Files on the person's own machines (STO-001 to STO-015 of [bulk-data-placement-plan.md](../plans/bulk-data-placement-plan.md), OD-OFR12), approved by R-675; tasks BDP1 to BDP8. The cap (OFR-042) and the usage lines of storage (OFR-043, OFR-044). Live Stripe with tax, wallets, Portal and webhook (OFR-050 to OFR-058). The pricing page, the legal pages and the account page (OFR-064 to OFR-070). Support and the status page (OFR-080, OFR-081). HM-D2, HM-D5, HM-D8 decided.
2. **Solo yearly.** Private AC-D26.
3. **Solo Plus.** The load test, then OFR-010, OFR-011 and OFR-014.
4. **Hosted AI.** OD-OFR2, OD-OFR3, OD-OFR4 and OD-E33 decided; OFR-031 to OFR-041; OFR-076 and OFR-077.
5. **Team.** OFR-045 to OFR-047, OFR-059 to OFR-061, and the privileged-access controls of the team hub.
6. **Enterprise.** OFR-062 and OFR-063.

At any time: the waitlist toggle (OFR-071), the Enterprise contact form (OFR-072), and the self-host
relay steps (OFR-075). Cloud machines follow [cloud-machines.md](../proposals/cloud-machines.md) and need OFR-042 first.

## 7. Conflicts with documents that exist

| Where | Text today | Conflict | Proposed change |
| --- | --- | --- | --- |
| [ai-direction.md](../proposals/ai-direction.md) Section 3 | "Anima does not sell tokens." | Solo includes an AI allowance and sells more AI on top. | Resolved: OD-OFR3 decided (R-676); the line is changed |
| [agent-threads.md](../proposals/agent-threads.md) THR-244; [hosted-mode.md](../proposals/hosted-mode.md) HMD-088 | No bundled-model bar until Anima.ing sells model access; bundled model access "if or when" | Hosted AI is that product. | Show the bar when OFR-035 measures real use. No change of text until OD-OFR3. |
| [extensions-plan.md](../plans/extensions-plan.md) MGW-014; R-131; R-465 | The provider returns a cost; the hub carries no model request; OD-E33 decided (R-705: the hub keeps a route for cloud models only) | DeepInfra returns token counts only. The gateway of OFR-032 is outside the hub. | The gateway prices the counts (OFR-035). OD-E33 decides the path. |
| [hosted-mode.md](../proposals/hosted-mode.md) HMD-051; R-159 (e) | The hub of a past-due paid account is deleted after 30 days | A member hub that fell back to the free rules must not be deleted under this rule (decision 5). | HMD-051 applies only to hubs that sleep for a failed payment (OFR-047). |
| Private: the pool plan ACL-011, ACL-045, AC-D25 | A hub never changes account or plan; no free hub beside a paid hub | Blocks OFR-011, OFR-012 and OFR-047. | Resolved: OD-OFR7 decided (R-676); the private pool plan changes these rules |
| Private: the pool plan AC-D18 | No allowance for the beta | Each paid plan includes allowances. | The allowances begin at the paid launch. AC-D18 stays for the beta. |
| Private: the pool plan AC-D14, AC-D22 | An asleep hub is billed as a running one | A hub that sleeps for a failed payment may need a different charge. | OFR-048 and private AC-C-D1 |
| Private: the site plan HUB-D5 | Open: what happens to an unused free hub | R-164 decided it on 2026-11-18. | Mark HUB-D5 as decided by R-164. |
| Private: the site account page | "Add a card to run hubs in the cloud. Each month you pay for what you used, plus tax." | HUB-D1: a free hub needs no card. | OFR-070 |
| [one-click-plan.md](../plans/one-click/one-click-plan.md) MBR-002 | A password for each member | HMD-038: the account is the only way into a hosted hub. | Team uses accounts (OFR-059). |
| [cloud-machines.md](../proposals/cloud-machines.md) CVM-010, CVM-019 to CVM-024 | A spending cap for cloud machines | The offering has one cap for the account. | OD-OFR5 |
| [shared-pool-hosting.md](../proposals/shared-pool-hosting.md), [hosted-mode.md](../proposals/hosted-mode.md), [cloud-machines.md](../proposals/cloud-machines.md) | Price and cost figures | R-434: no price or cost in this repository. | Task OF14 |
| [bulk-data-placement.md](../plans/bulk-data-placement-plan.md) | Parked until after the hosted launch (R-161) | Decision 3 lets a hub keep files on the person's own machines (OD-W9). | Resolved: OD-OFR12 decided B (R-676); the proposal is unparked. Version 2 of the proposal holds the open decisions OD-STO1 to OD-STO11. |

## 8. Open decisions

| ID | Question | Recommendation |
| --- | --- | --- |
| OD-OFR1 | Does this proposal serve row 4.17 (the hosted mode and the shared pool), or does the hosted offering get a row of its own? | Decided (R-676, 2026-12-03): row 4.17. The operator answered "A: row 4.17". |
| OD-OFR2 | Where does the inference gateway run? (A) In the private pool service, which holds the provider key and gives each account a gateway token. (B) A scoped provider token for each account, given to the hub. (C) The provider key on each hosted hub. | Decided (R-676, 2026-12-03): A, the gateway runs in the private pool service. The operator answered "A: pool service". |
| OD-OFR3 | Does Section 3 of [ai-direction.md](../proposals/ai-direction.md) change from "Anima does not sell tokens" to: hosted plans include model access through the Anima.ing gateway, and the person's own keys stay the default for self-host? | Decided (R-676, 2026-12-03): yes. The operator answered "A". Section 3 of ai-direction.md now says so. |
| OD-OFR4 | DeepInfra's subprocessor page (2024-09-06) names Amazon Web Services and Google Cloud Platform. Does the supplier rule of the business plan cover the subprocessors of a supplier? (A) Ask DeepInfra for its current list and where its GPUs run, then decide. (B) The rule covers direct suppliers only. (C) The rule covers subprocessors; choose a different provider. | **Open.** Recommendation: A. The page is two years old, and DeepInfra's blog says that it runs its own GPUs. Build nothing that depends on the answer until DeepInfra replies. |
| OD-OFR5 | Is the spending cap one cap for the account, or one cap for each kind of use? | Decided (R-676, 2026-12-03): one cap for the account, with the use of each kind shown; CVM-010 becomes part of it. The operator answered "A: one account cap". Later the same day the operator added one exception: a rented machine in the fixed mode of CVM-029 is outside the cap ("Yes, send it"). |
| OD-OFR6 | What stops at the cap? (A) New paid use stops: AI falls back to the cheap-model pool; storage refuses new writes above the included size, and reads and deletes still work; a running cloud machine stops, and its disk is kept. (B) As A, but a running cloud machine runs on and the cap is a warning for machines only. | Decided (R-676, 2026-12-03), with a grace period. At the cap, a grace period lets work finish. If the person does not raise the cap or upgrade the plan in that period, the stops of A apply, cloud machines included. The person can turn on an automatic upgrade or automatic billing, with a limit that the person sets. OD-OFR15 and OD-OFR16 hold the open parts. |
| OD-OFR7 | The pool keeps the account and the plan of a hub fixed (private ACL-011, AC-D25, ACL-045). How do a change of plan, a change of size and the fallback of a member hub work? (A) The plan and the size change in place, with an entry in the usage log. The account stays fixed. A member hub gets a "paid by" field, not a new account. (B) A new hub is made and the data moves at each change. | Decided (R-676, 2026-12-03): A. The plan and the size change in place, with an entry in the usage log; the account stays fixed; a member hub gets a "paid by" field. The operator answered "A: in place". |
| OD-OFR8 | When does a paid hub sleep for a failed payment? (A) At the first failed attempt (HUB-D2 as built). (B) When Stripe's retries end; the first failure starts the emails of OFR-056. | Decided (R-676, 2026-12-03): B. The hub sleeps when Stripe's retries end; the first failure starts the emails of OFR-056, and the 30 days of R-159 (e) count from it. The operator answered "B: retries end". |
| OD-OFR9 | What happens to storage, AI and cloud machines when a payment fails? (A) AI stops. Storage becomes read-only and is kept until the delete of R-159 (e). Cloud machines stop, and their disks are kept until the same day. (B) All are deleted at once. | Decided (R-676, 2026-12-03): A, when the paid hubs sleep (OD-OFR8). AI stops; storage becomes read-only and is kept until the delete of R-159 (e); cloud machines stop and keep their disks until the same day. The operator answered "A: keep until day 30". |
| OD-OFR10 | How are hosted hubs backed up, and who holds the key? (A) A paid hub each day; a free hub each time it goes to sleep, not more than once a day. The pool's key store holds a key for each hub, and only the restore job reads it. (B) As A, but free hubs have no backup. | Decided (R-676, 2026-12-03): B. A paid hub is backed up each day, and the pool's key store holds a key for each hub that only the restore job reads; a free hub has no backup. This changes HMD-014 for free hubs. The operator answered "B". |
| OD-OFR11 | Which storage supplier is first? (A) Cloudflare R2. (B) Hetzner Object Storage (EU only). (C) Backblaze B2. | Decided (R-676, 2026-12-03): B, Hetzner Object Storage, first; Tigris is the option to move toward. The operator wrote "We can keep Hertzner now but keep rigris as an option for things to move towards". OD-OFR19 asks how keys, use and encryption work on Hetzner. |
| OD-OFR12 | Does a hub keep files on the person's own machines (OD-W9) at launch? (A) No: at launch, only the person's own S3 bucket; [bulk-data-placement.md](../plans/bulk-data-placement-plan.md) stays parked. (B) Yes: unpark it now. | Decided (R-676, 2026-12-03): B. [bulk-data-placement.md](../plans/bulk-data-placement-plan.md) is unparked and is part of stage 1 of the launch. Its requirements STO-001 to STO-011 still need a ruling before a build. The operator answered "B: unpark it now". |
| OD-OFR13 | Where do the entries of the Enterprise contact form and the waitlist toggle go? (A) The store of the account site, with an email to the operator for each Enterprise entry. (B) A form service of a third party. | Decided (R-676, 2026-12-03): A. The entries go to the store of the account site, with an email to the operator for each Enterprise entry. The operator answered "A: our own store". |
| OD-OFR14 | What does the team hub include? (A) The Solo Plus size with the allowances of one Solo hub. (B) The Solo Plus size and no allowance. | Decided (R-676, 2026-12-03): A. The team shares the allowances of one Solo hub on the team hub. The operator answered "A: one shared Solo". |
| OD-OFR15 | How long is the grace period at the cap (OD-OFR6), and is the use in it limited by an amount too? | Decided (R-676, 2026-12-03): the grace period lasts until use reaches 102.5% of the cap, with warnings at 80% and 100%. In it, the app offers an upgrade of the account, Pay now (OD-OFR18, first called a reset) and to stop or move the work. At 102.5%, use goes on, billed on top, if the person turned on automatic billing; else the stops of OD-OFR6 apply. The use from 100% to 102.5% is not billed: it is a buffer that Anima.ing absorbs. |
| OD-OFR16 | How is use above the allowances paid? (A) On the monthly invoice up to the cap (as decided on 2026-12-02); automatic billing lets use go on past the cap up to a second limit that the person sets. (B) Prepaid credit that use takes from; automatic billing buys more credit up to a monthly limit that the person sets. And what does the automatic upgrade change: the plan (for example free to Solo), or the cap? | Decided (R-676, 2026-12-03): A, on the monthly invoice up to the cap; automatic billing lets use go on past the cap up to a second limit that the person sets. The operator answered "A: monthly invoice". What the automatic upgrade changes is OD-OFR17. |
| OD-OFR17 | What does the automatic upgrade of OD-OFR6 change? (A) A free hub that reaches its usage line or relay allowance becomes Solo, and a Solo hub becomes Solo Plus when its load stays high. (B) Only a free hub becomes Solo. (C) Nothing changes by itself; the app offers the upgrade. | Decided (R-676, 2026-12-03): A, both upgrades, when the person turned on the automatic upgrade. A free hub that reaches its usage line or relay allowance becomes Solo, and a Solo hub becomes Solo Plus when its load stays high. The operator answered "A: both upgrades". |
| OD-OFR18 | What does a reset at the cap do (OD-OFR15, OFR-085)? (A) The person pays the use of the month so far at once, and the meter starts again at zero under the same cap. (B) The person buys one more allowance for the month. (C) The cap rises once, for this month only. | Decided (R-676, 2026-12-03): A. The person pays the use of the month so far at once, and the meter starts again at zero under the same cap. The operator answered "A: pay and restart". Later the same day the operator chose a review that keeps it, names it "Pay now", and puts a bought allowance reset beside it (OFR-086), answering "Reviewer's version". Superseded by R-906 (answer 11): there is no Pay now (OFR-085). |
| OD-OFR19 | Hetzner makes S3 keys in its Console only, a key reaches each bucket of the project unless a bucket policy narrows it, and it does not encrypt at rest by default. How do OFR-024, OFR-025, OFR-027 and OFR-029 work on it? (A) A storage gateway in the private pool service: it gives each account its own keys, measures the use of each account and encrypts; Hetzner sees one project key. (B) A bucket for each account, narrowed by a bucket policy, with keys made by hand in the Console. (C) No keys for the person at launch; the hub and the backups use the storage, and the hub encrypts. | Decided (R-676, 2026-12-03): A, a storage gateway in the pool service (OFR-088). The operator asked "what do you think?", then wrote "oh wait no A is obvious". |
| OD-OFR20 | How do bought AI credit packs (OFR-087) and use on the monthly invoice (OD-OFR16) work together? (A) Use above the allowance takes from bought credit first, then goes on the invoice up to the cap; bought credit does not count against the cap and carries over to the next month. (B) As A, but bought credit ends at the end of the month. (C) Packs replace AI use on the invoice: above the allowance, AI needs a pack; the invoice keeps storage and cloud machines only. (D) As A, but bought credit ends 12 months after it was bought. | Decided (R-676, 2026-12-03): D. The operator answered "D: ends after 12 months". Counsel must check the end date against the rules on prepaid value. Superseded by R-906 (answer 13): there are no AI packs (OFR-087). |
| OD-OFR21 | Does a free hosted hub get hosted AI, once hosted AI is approved (OD-OFR4)? (A) None: the AI allowance is a feature of the paid plans. (B) A small capped pool of cheap models that slows down at its cap and never bills. | Asked in a side chat of the orchestrating session. | Decided (R-676, 2026-12-03): B. It has no effect before OFR-031 to OFR-041 are approved. The size of the pool is not set. The operator answered "Small capped pool" (3:48 PM PT). |
| OD-OFR22 | A Solo hub's disk fills at about 35 devices with 30 days of raw samples (load test of 2026-12-03). What protects it? (A) Raw samples kept 14 days by default on Solo, so about 75 devices fit; the person may choose a longer period up to what the disk holds; a guard warns at 80% of the disk and deletes the oldest raw samples first before the disk is full. (B) Keep 30 days; warn at 80% and offer Solo Plus or a shorter period; the guard trims at 95%. (C) Keep 30 days and give Solo about 40 GB of disk. (D) A device line on Solo: 25 devices, then the app offers Solo Plus. | A. It keeps the guide of 10 to 25 devices with room to spare, and no hub breaks from a full disk. The figures are from a Docker VM on a Mac, not from a pool host. | Decided (R-676, 2026-12-03): A (OFR-089). The operator answered "A: 14 days, guard" (3:52 PM PT). |
| OD-OFR23 | When does the load of a Solo hub stay high (OFR-014, OD-OFR17)? The load test of 2026-12-03 found processor and memory far below the slice and the disk full first. (A) On 7 days in a row, the disk is above 80% of the slice (the warning of the guard of OFR-089), or the average processor or memory use of the day is above 80% of the slice. (B) The disk only: above 80% on 7 days in a row. (C) The signals of A over 24 hours. (D) The signals of A over 30 days. | A. The disk comes first; processor and memory stay as a second signal for work that the test did not measure (remote desktop, file transfer). Seven days keep a short peak from an automatic upgrade, which charges the card. | Decided (R-676, 2026-12-03): A (OFR-014). The operator answered "A: any signal, 7 days" (4:00 PM PT). |
| OD-OFR24 | How does Pay now (OFR-085) charge the card, when the key of the pool service may write invoices and invoice items only (OFR-057)? (A) The invoice command of the pool service makes a one-off invoice of the use so far, and Stripe charges the saved card as it charges the monthly invoice; the key does not change. (B) As A, and the pool service also starts the payment itself, with a key that may also write payment intents (a change of OFR-057). (C) The site makes the charge, and the pool service starts the meter again when the site reports the payment. (D) Pay now sends an invoice with a link to pay, and the meter starts again when the person pays. | A. It adds no new path and keeps the key narrow. The test in the Stripe sandbox (task T15 of the pool service) shows when the charge is made; if the key cannot do it, the operator decides again. | Decided (R-676, 2026-12-03): A (OFR-085). The operator answered "A: one-off invoice" (4:06 PM PT). Superseded by R-906 (answer 11): there is no Pay now to charge (OFR-085). |
| OD-OFR25 | How long do Stripe's retries of a failed payment run (OD-OFR8, OFR-056)? A window of a month or more would bring the delete of day 30 before the hub sleeps. (A) 2 weeks, up to 8 tries, the default of Stripe for a new account. (B) 1 week. (C) 3 weeks. (D) 1 month, and the delete 30 days after the hub sleeps (a change of R-159 (e)). | A. About 2 weeks of normal use with a notice, then about 16 days of sleep with the data kept. The email of day 14 comes when the hub sleeps. | Decided (R-676, 2026-12-03): A (OFR-056). The operator answered "A: 2 weeks" (4:11 PM PT). |
| OD-OFR26 | Is HMD-051 of [hosted-mode.md](../proposals/hosted-mode.md) approved: the hub of a paid account whose payment failed is deleted 30 days after the first failed payment, with warning emails before? (A) Approve as written. (B) Approve, and add a download of the data of the hub while it sleeps, until the delete. (C) Approve, and keep the last backup for 30 more days after the delete. (D) Leave it not approved; the rule of the site and OFR-056 carry it. | A. The text says only what R-159 (e), OD-OFR8 and OD-OFR25 decide. | Decided (R-676, 2026-12-03): B (HMD-051, OFR-090, task OF18). The operator answered "B: add a download" (4:13 PM PT). |
| OD-OFR27 | What does the download of OFR-090 hold? (A) A whole-hub copy: the latest daily backup, with its backup key shown once to the owner after a fresh sign-in; a self-hosted hub restores it with a restore command; the owner may then also read the backup key (a change of OFR-017). (B) A readable export: the CSV files of UI-035 and the checks document of CHK-024 of the design specification, made from the backup, with no secrets. (C) Both. (D) No new file: the hub wakes read-only for the owner, and its own exports work. | A. The person can take the whole hub, with its secrets, to the self-hosted build. | Decided (R-676, 2026-12-03): A (OFR-090, OFR-017). The operator answered "A: whole-hub copy" (4:15 PM PT). Changed by R-877 (2026-12-12): the copy is made at the press of the button, not taken from the backup, and the backup key is not given. |
| OD-OFR28 | Where does the owner get the download of OFR-090? The hub sleeps, so its own pages are not there. (A) The account page of the site, after a fresh sign-in; the emails of days 14 and 27 of OFR-056 link to it. (B) In the application, on the card of the hub, which asks the site for the copy. (C) Both. (D) Only a link in the warning emails that works for a short time, with a sign-in when it opens. | A. One place to build and protect; it works when the application is not installed. | Decided (R-676, 2026-12-03): A (OFR-090). The operator answered "A: account page" (4:16 PM PT). |
| OD-OFR29 | All hubs have addresses below `hub.anima.ing`, so a browser counts them and the account site as one site: a cookie that the page of one hub sets can reach the others and the account site. How are they kept apart? (A) Ask the Public Suffix List to list `hub.anima.ing`. (B) The hubs on a registered domain of their own, also asked for the list. (C) Accept, with each cookie that matters named `__Host-`, and no public page or application below `anima.ing`. (D) C now, and A before other people use the door. | B. The account site is kept apart at once, whatever the list decides; the list may decline a small project. | Decided in part (R-676, 2026-12-03; OFR-091): the operator first answered "offer own domain as a paid plan perk, otherwise public hub is their username/name (however it's inputed) then hub.anima.ing" (4:22 PM PT), and then changed it: "actually we can have their UID as the prefix and then let them be able to change the prefix with the solo plan or use their own domain" (4:24 PM PT). The hubs stay below `hub.anima.ing`. The public address of a hub is its identifier, then `.hub.anima.ing`, as private ACL-047 already gives it. On Solo, the person can change that prefix or use their own domain. Not decided: A, and what holds until then. |
| OD-OFR30 | A free account has one free allowance on the relay, whatever the number of its hubs (OFR-015). Is the free hosted hub of the account in that one allowance? (A) One allowance for the account, shared by its free hosted hub and its self-hosted hubs. (B) The self-hosted hubs get their own allowance of the same size, on top of that of the hosted hub. (C) The self-hosted hubs get a smaller allowance, on top of that of the hosted hub. | A. "One allowance for each account" stays true, more hubs give no more free relay, and the pricing page keeps one figure. A self-hosted hub uses its own server as its relay by default, so the relay of Anima.ing is mainly its fallback. | Decided (R-676, 2026-12-03): A (OFR-015). The operator answered A, with the size (4:29 PM PT). The size is kept outside this repository (R-434). Whether the hub in the application shares it too is OD-OFR31. |
| OD-OFR31 | Once the relay counts and slows each hub, the free hub in the application of a person who signed in moves to the relay with the free allowance. Does it share the one allowance of the account of OD-OFR30? (A) Yes: every free hub of the account takes from one allowance. (B) It gets its own allowance of the same size, on top. (C) It gets a smaller allowance of its own, on top. | A. A sign-in makes a free hosted hub, so an allowance of its own would double the free relay of nearly each person who signs in; one rule covers each free hub, with one measure on the card "Your hub". | Decided (R-676, 2026-12-03): A (OFR-015). The operator answered "a" (4:32 PM PT). |
| OD-OFR32 | On Solo, the person can change the prefix of the address of the hub (OFR-091). A stranger who takes a prefix that its owner gave up gets each old link and bookmark to it, and a page there can look like the sign-in of the old hub. What happens to such a prefix? (A) It is held for 90 days: the old address forwards to the current address of the hub, and no other hub can take it; then any hub can take it. (B) It is never used again. (C) It is free at once, with no forward. (D) It is free at once, and the old address forwards until a different hub takes it. | A. The hold closes the path for phishing, the forward keeps old links working while people change them, and good names are not lost for good. | Decided (R-676, 2026-12-03): A (OFR-091). The operator answered "a" (4:39 PM PT). |
| OD-OFR33 | What may a prefix that the person chooses on Solo hold (OFR-091)? The door takes the first label of the host for the identifier of a hub, so a chosen prefix must never look like one. (A) 3 to 20 lowercase letters, digits and single hyphens, no hyphen at either end; the names of Anima.ing and each prefix that starts with `anima` kept back; a list of well-known brands and offensive words refused; the first to ask gets a free prefix. (B) The same form, but only the names of Anima.ing kept back; brands and offensive words handled by hand when reported. (C) As A, and a person checks each new prefix before it is used. | A. The length keeps a prefix apart from an identifier, the names kept back stop a hub from posing as Anima.ing, and the list stops pages for phishing below the domain of Anima.ing, with no wait for a person. | Decided (R-676, 2026-12-03): A (OFR-091). The operator answered "a" (5:07 PM PT). Not checked: that each identifier of a hub is longer than 20 characters; the site therefore also refuses each prefix that the door could take for an identifier. |
| OD-OFR34 | How does the person add an own domain to a Solo hub, and how is it checked (OFR-091)? A person who leaves can keep a DNS record that points to Anima.ing; if that record alone were the proof, a different account could take the domain. (A) Subdomains only: a `CNAME` record to the address of the hub and a `TXT` record with a token, both kept and checked each day; the domain is dropped, with an email, when one is gone; the door gets a certificate from Let's Encrypt. (B) Subdomains only, with the `CNAME` record as the only proof. (C) As A, and bare domains too, with an `A` record to fixed addresses of the pool. | A. The token stops a takeover, and a subdomain does not tie the DNS of the person to the addresses of the pool. | Decided (R-676, 2026-12-03): A (OFR-091). The operator answered "a" (5:30 PM PT). |
| OD-OFR35 | How are hubs kept apart for paying customers (private AC-D1)? Each hub is now a system container on the first pool host, and all share the kernel of the server, so a fault of the kernel that one hub reaches can reach each hub; a hub holds the sign-in data of the machines of its person. The first pool host cannot run virtual machines. (A) Containers for each hub at the launch, and virtual machines later, with no date. (B) A virtual machine for each paid hub from the first paying customer, on a US server that can run them; free hubs stay containers. (C) Virtual machines for each hub from the launch. (D) Containers, with a paid review of their setup from outside before the launch. | B. A paid hub gets its own kernel; free hubs keep their low cost and accept the risk of the shared kernel. | Decided (R-676, 2026-12-03): B. The operator answered "B: VMs for paid" (6:49 PM PT). Changed by OD-OFR37 (7:00 PM PT): the server is a dedicated server of Hetzner in Germany or Finland, not a server in the US. Changed by R-829 (OD-OFR37, 2026-12-11): paid hubs start as containers on the first pool host, as free hubs are, until a server for virtual machines is rented; until then the risk of the shared kernel is accepted for paid hubs too. Stronger isolation (containers sandboxed with gVisor, or virtual machines on the AX42) waits until the number of customers justifies it. |
| OD-OFR36 | How does the pool service know that a request comes from the site (private AC-D2)? The site calls it over the public internet with one bearer token over HTTPS. The token alone does not stop a token from a log, a request that is sent again, or a changed body. (A) Signed requests: an HMAC over the method, the path, a timestamp and the body, refused after 5 minutes or for a request ID seen before; the token stays. (B) Mutual TLS: the site shows a client certificate. (C) The token only, changed often. (D) A tunnel with service tokens, a new supplier on the path. | A. It closes the three gaps at a small cost, as signed webhooks do. | Decided (R-676, 2026-12-03): A, before the first paying customer. The operator answered "A: signed requests" (6:51 PM PT). |
| OD-OFR37 | Which servers run the hubs (OD-OFR35)? The first pool host in Hillsboro is a cloud server of Hetzner and cannot run virtual machines; no cloud server that was checked says that it can; the dedicated servers of Hetzner are only in Germany and Finland. (A) Hetzner for the free hubs, and a bare-metal server of a different supplier in Hillsboro for the virtual machines of paid hubs, rented when the first paying customer is near. (B) Hetzner only: paid hubs start as containers until a server for virtual machines is rented. (C) All hubs on the different supplier in Hillsboro. (D) The virtual machines of paid hubs on a dedicated server of Hetzner in Germany or Finland, so that Hetzner stays the one supplier, with paid hubs in the EU. | A. It keeps Hetzner for now and keeps paid hubs near the first pool host. | Decided (R-829, 2026-12-11): B, in place of D. In a side chat of the operator's session "Paid plan launch setup", told that a virtual machine mainly gives each hub its own kernel, and shown containers on the first pool host (B), recommended, containers sandboxed with gVisor, a managed host of micro virtual machines of a new supplier, and virtual machines on the AX42 as planned, and asked "Do you want paid hubs to launch as containers on `pool-hil-1` (option B), and keep the AX42 for later?", the operator answered "Yes, use containers" (2:51 PM PT). Paid hubs start as containers on the first pool host until a server for virtual machines is rented; the AX42 is kept for later. Stronger isolation (gVisor, or the AX42 with virtual machines) waits until the number of customers justifies it; until then the risk of the shared kernel of OD-OFR35 is accepted for paid hubs too. OD-OFR35, OD-OFR38, OD-OFR41, OFR-012 and HM-D5 change so. Before: decided (R-676, 2026-12-03): D. The operator first answered "Just keep hertnzner for now" (6:55 PM PT), then wrote "Okay if they can't run VM's deep infra can host GPUs but we can swap to swomethings also is Tiger something we should be using?" (6:56 PM PT), and, asked again with these four options, answered "D" (7:00 PM PT). Then asked which server, with an AX42 in Falkenstein recommended, against an AX42 in Helsinki, a bigger AX102 in Falkenstein, or a choice later, the operator answered "A: AX42 Falkenstein" (7:02 PM PT): an AX42 (8 cores, 64 GB) in Falkenstein, Germany, rented before the first paying customer. How the door and the relay reach paid hubs there: OD-OFR38. HM-D5 changes for paid hubs. |
| OD-OFR38 | How does a browser reach a paid hub on the server in Falkenstein (OD-OFR37)? The door and the relay run on the first pool host in Hillsboro. The door reaches each hub through a socket on that host (private ACL-024). The pool service drives each hub with Incus commands, so in each option it needs a private path to the new server. A hub connects out to the relay, so the relay needs no path. Measured from the operator's computer on 2026-12-03: 26 ms to the first pool host and 163 ms to Falkenstein; Hillsboro to Falkenstein is not measured. (A) One door in Hillsboro, over a private WireGuard link to the server; a forwarder on the first pool host keeps one socket for each hub, so the door does not change. (B) A second door on the server, and the names of paid hubs point at it. (C) The first pool host passes the encrypted traffic of the names of paid hubs, by name (SNI), to a door on the server. (D) Cloudflare Tunnel in front of both servers. | A. The door, its return address after a sign-in, its wildcard name, the forward of a held prefix (OD-OFR32) and the target of an own domain (OD-OFR34) stay as built, and one door is reviewed (HM-T32). Against it: a visitor in Europe crosses the Atlantic twice, and when the first pool host or the link stops, no browser reaches a paid hub. | Decided (R-676, 2026-12-03): A. The operator answered "A: one door" (7:07 PM PT). While paid hubs are containers on the first pool host (OD-OFR37, changed to B by R-829, 2026-12-11), the door reaches them through their sockets on that host, as it reaches free hubs, and no link is needed; A applies when paid hubs move to a server of their own. |
| OD-OFR39 | Which cap does a new account start with (OFR-042)? The cap covers only the use on top, not the price of the plan or tax. A free account has no card, so the cap first acts on a paid plan. At launch the only use on top is storage above the included size; hosted AI and cloud machines are not built. (A) A small amount. (B) A larger amount, with room for one metered cloud machine later. (C) Zero: no use on top until the person raises the cap. (D) A large amount that almost never stops work. The amounts are kept outside this repository (R-434). | A. A first bill above the plan stays small, and extra storage works at once; the person raises the cap when cloud machines exist. | Decided (R-676, 2026-12-03): A. The operator answered A, with the amount kept outside this repository (R-434) (7:12 PM PT). |
| OD-OFR40 | Which response target does Solo email support have, and does the pricing page publish it (OFR-080)? One person answers support at launch, with a first reply by an AI agent that reads the documentation. (A) "Email support, with a reply aimed for within two working days", published. (B) The same with one working day. (C) Two working days as an internal aim only; the page says "Email support". (D) "Email support, best effort", with no time. | A. One person can keep it through a day away, and a published aim stops most questions about whether a message arrived. It is an aim, not a guarantee. | Decided (R-676, 2026-12-03): A. The operator answered "A" (7:14 PM PT). |
| OD-OFR41 | What happens when a person cancels Solo (OFR-054)? Solo is on the monthly invoice for the time the hub existed; a plan changes in place (OD-OFR7), but a paid hub and a free hub are on different servers (OD-OFR37); an account has at most one free hub. (A) The hub falls back to free at once: the charge of Solo stops then; storage becomes read-only for 30 days, then is deleted; backups stop; an own domain stops, and a chosen prefix is held for 90 days. (B) Solo runs to the end of the calendar month, then falls back as in A. (C) The hub stops at once, everything is kept for 30 days for export, then deleted. (D) The person chooses at the cancel: fall back as in A, or delete everything now after an offer to export. | A. It charges exactly the time used, matches "at any time" on the page, keeps the person's hub and devices, and takes the storage rule of a failed payment. Against it: the move between the two servers is work to build. | Decided (R-676, 2026-12-03): A. The operator answered "A: free at once" (7:16 PM PT). The unused part of the charge at an upgrade: OD-OFR42. Not decided: a hub whose data is larger than the disk of a free hub. While paid hubs are containers on the first pool host (OD-OFR37, changed to B by R-829, 2026-12-11), the fall back to free needs no move between servers. |
| OD-OFR42 | What happens to the unused days of the charge at an upgrade when the person cancels Solo in the same month (OD-OFR41)? At an upgrade the rest of the month on Solo is charged at once, pro rata by day (private AC-D25); later months are on the monthly invoice for the time used. (A) A refund of the unused days to the card, pro rata by day, at the cancel. (B) A credit on the account for later invoices, with no end. (C) No refund of the first month. (D) A refund only within 14 days of the upgrade. | A. The page can say that Solo stops being charged at the cancel with no exception, and it is one partial refund in Stripe at most once for each upgrade. Against it: Stripe does not return its fee on the first charge. | Decided (R-676, 2026-12-03): A. The operator answered "a" (7:19 PM PT). |
| OD-OFR43 | How soon is the data of a deleted account deleted (OFR-030)? The storage goes with the hub (OFR-030); the daily backups of a paid hub are in the storage of the account, sealed with a key for each hub that only the restore job reads (OFR-016 to OFR-018, OD-OFR10); a free hub has no backup. (A) 7 days after the delete, with a link by email that undoes it; the hubs stop at once. (B) At once, after an offer to download. (C) 48 hours after the delete, with a link that undoes it. (D) 30 days after the delete, with a link that undoes it. | A. It undoes a mistake, or a delete from a stolen sign-in, and still deletes soon. | Decided (R-676, 2026-12-03): A. The operator answered "A: 7 days" (7:21 PM PT). Not decided by it: how long the records of billing and tax are kept. |
| OD-OFR44 | What starts again the 60 days after which a free hub with no sign-in is deleted (R-164, HMD-021 of [hosted-mode.md](../proposals/hosted-mode.md))? The application keeps the person signed in, and whether its refresh of the token reaches the site is not checked (HM-D13). Each hub records when each computer is connected (HMD-047); the sleep after 15 minutes needs the same data. (A) A sign-in, a refresh of the token of the application, or a day with a device of the account connected to the hub. (B) Only a sign-in at the site or in the application. (C) A sign-in or a refresh of the token; devices do not count. (D) Only a device connected to the hub. | A. A hub that is in use is never deleted, and the data is the data that the sleep needs. Against it: a free hub with one device that is always connected is never deleted. | Decided (R-676, 2026-12-03): A. The operator answered "A: any use" (7:23 PM PT). HMD-021 and HM-D15 are changed. The warnings: OD-OFR45. |
| OD-OFR45 | Which warnings go out before a free hub is deleted (OD-OFR44)? R-164 says "delete at 60" with warning emails; HMD-021 says that the hub is paused at 60 days and deleted after a warning. A free hub has no backup (OD-OFR10). A failed payment sends emails 1, 14 and 27 days after the first failure (OFR-056). (A) Emails 14, 7 and 1 days before; the delete at day 60. (B) One email 7 days before; the delete at day 60. (C) A pause at day 60 with an email, an email at day 74, the delete at day 90. (D) One email 1 day before; the delete at day 60. | A. Three chances before a delete that cannot be undone, with the email job of a failed payment. | Decided (R-676, 2026-12-03): A. The operator answered "A: 14, 7, 1 days" (7:24 PM PT). HMD-021 and HM-D15 are changed. |
| OD-OFR46 | Do the hosted plans launch as a beta, and with which promise of uptime (OFR-081)? Each paid hub runs on one server (OD-OFR37), reached through one door (OD-OFR38); the free hubs share one pool host; the monthly restore on a different host (OFR-018) is not built. (A) "Beta", no service level, and a public status page; the label goes when the restore runs and a second server exists. (B) No beta label; no promise of uptime in the terms. (C) No beta label; an aim of 99.5% a month with no credits. (D) A service level of 99.9% with credits. | A. It says honestly that each hub has one server, and the status page takes the questions of an outage. Against it: the label can slow paid sign-ups. | Decided (R-676, 2026-12-03): A. The operator answered "A: beta, status page" (7:27 PM PT). |
| OD-OFR47 | Which supplier sends the automated emails (OFR-092)? The emails before a delete (OFR-030, OFR-056, OD-OFR45) must arrive. The mail of `anima.ing` is on Proton. Proton permits sending from an application on a paid plan, but it does not publish its limits, says that it is not made for bulk mail, gives no bounce reports, and can stop the sending of the whole account. Postmark, SendGrid, Resend and Mailtrap run on Amazon Web Services, and Mailgun, Mailjet and Brevo on Google Cloud, so the supplier rule excludes them. (A) Proton at the launch, from an address and token of its own, and Scaleway before the first warning of a delete. (B) Scaleway Transactional Email from the launch; Proton stays for the mail that people write. (C) Proton only. (D) A different supplier: SMTP2GO, Lettermint or Cloudflare Email Service. | B. It gives bounce reports and a reputation that is not the one of the mailbox of the operator from the first day. Against it: one more supplier. | Decided (R-829, 2026-12-11): D, Cloudflare Email Service (Email Sending), in place of B. In a side chat of the operator's session "Paid plan launch setup", shown Scaleway Transactional Email (B), recommended, Cloudflare Email Service, Proton, a mail server of the operator's own and smaller senders in the EU, and asked "Do you want to go ahead with Scaleway, or should I check Cloudflare Email Sending's current status first?", the operator answered "Lets just use cloudflare" (3:00 PM PT), against the recommendation. Not decided: the sending address; a subdomain such as `notify.anima.ing` is proposed (OFR-092). Before: decided (R-676, 2026-12-03): B. The operator answered "B: Scaleway now" (7:30 PM PT). |
| OD-OFR48 | What does the cap count (OFR-042)? The pool measures the use as it occurs, and Stripe Tax gives the tax only on the invoice. (A) Only the use on top, before tax; the price of the plan and tax are outside the cap. (B) The use on top with its tax. (C) The whole bill: the price of the plan, the use on top and tax. (D) The price of the plan and the use on top, before tax. | A. The meter and the warnings at 80% and 100% show exact numbers, and the starting cap of OD-OFR39 stays for use on top. Against it: the card is charged more than the cap, by the price of the plan and tax. | Decided (R-676, 2026-12-03): A. The operator answered "A: use on top only" (7:54 PM PT). |
| OD-OFR49 | How does the status page of OFR-081 run? It must not run on the pool host or on anything that it watches, and not on AWS, GCP or Azure. (A) A Cloudflare Worker with a cron, in the private site repository. (B) Better Stack, a hosted service. (C) Upptime, on GitHub Actions and GitHub Pages. (D) Gatus or Uptime Kuma on a new small server. | A. Cloudflare holds the DNS and sends the email already, its free plan allows the cron and the writes, and the page has the look of the site. Against it: the code is ours to keep, no alert is built, every check comes from Cloudflare's network, and an outage of Cloudflare takes the page down with the DNS. | Decided (R-901, 2026-12-17): A. The operator answered "A" (8:33 PM PT). |

These decisions of other documents must also be made before a stage of Section 6:

| Owner | Decision | Stage |
| --- | --- | --- |
| [hosted-mode.md](../proposals/hosted-mode.md) | HM-D2 (the usage line; decided on 2026-12-03: 10 devices, 14 days of history), HM-D5 (region; decided on 2026-12-03), HM-D8 (a sleeping hub; decided on 2026-12-03: keep 15 minutes and 30 seconds) | 1 |
| Design specification Section 3.12 | OD-22: the words of the site about the paid hosted option (decided on 2026-12-03: approved, with each gate kept) | 1 |
| [hosted-applications-plan.md](../plans/hosted-applications-plan.md) | OD-HOST-39 (decided on 2026-12-03: paid plans only), OD-HOST-40 (decided on 2026-12-03: the relay allowance) | 1 |
| Private pool plan | AC-D1, AC-D2, AC-C-D1 (decided on 2026-12-03) | 1 |
| Private pool plan | AC-D26 (the yearly plan; decided on 2026-12-03: the year is paid up front, as one invoice) | 2 |
| [extensions-plan.md](../plans/extensions-plan.md) | OD-E33 | 4 |
| [cloud-machines.md](../proposals/cloud-machines.md) | OD-CVM1 (decided by R-614 on 2026-12-02, replaced by R-NEW-owncloud) | After stage 1 |

## 9. Tasks in this repository

The tasks of the private repositories are in their own plans (Section 10). The requirements of each task are approved by R-676, except those of hosted AI (OFR-031 to OFR-041, OFR-076, OFR-077). Build a task only from its row (PLN-007).

| Task | Work | Requirements | Waits for | State |
| --- | --- | --- | --- | --- |
| OF1 | Change Section 3 of ai-direction.md as OD-OFR3 decides | OFR-031 | OD-OFR3 (decided). OFR-031 is not approved: the task waits for OD-OFR4 | Not started |
| OF2 | Add the Anima.ing gateway as one provider of the model gateway, with a token for each account; hub API, `anima` command, MCP tool, client (CMD-030) | OFR-033 | OD-OFR2 (decided), OD-E33 (decided, R-705). OFR-033 is not approved: the task waits for OD-OFR4 | Not started |
| OF3 | The card "Your hub" shows each allowance against its use: relay, storage, AI; and the use on top against the cap | OFR-013, OFR-015, OFR-042; HMD-017, HMD-088 to HMD-090 | R-676 approves OFR-013, OFR-015 and OFR-042; the measures of Section 5.4. The AI allowance on the card waits for OD-OFR4 | Not started |
| OF4 | Hosting > Storage shows the bucket of the account, its use against the included size, and its access keys | OFR-021, OFR-025 | R-676 approves OFR-021 and OFR-025 | Not started |
| OF5 | Settings for the person's own S3-compatible bucket, for backups and files | OFR-028, OFR-073 | R-676 approves OFR-028 and OFR-073 | Not started |
| OF6 | The upgrade prompt to Solo Plus, from the load of the hub | OFR-014 | R-676 approves OFR-014 and decides OD-OFR23 (when the load stays high); the load test | Not started |
| OF7 | The application shows the member hub and the team hub side by side | OFR-061 | R-676 approves OFR-061 | Not started |
| OF8 | Settle MBR-002 against HMD-038 in one-click-plan.md | OFR-060 | R-676 approves OFR-060 | Not started |
| OF9 | The documentation: the pricing link (UDOC-020) and the steps for a relay of one's own (HMD-086) | OFR-066, OFR-075 | R-676 approves OFR-066 and OFR-075; UD20; the pricing page | Not started |
| OF10 | The words of the pricing page, for the operator to approve under OD-22 | OFR-064 | R-676 approves OFR-064; OD-22 | Done (2026-12-03): the operator approved the words (OD-22, "A: approve, keep gates"); they are kept outside this repository (R-434) |
| OF11 | The relay counts relayed bytes for each hub: built as HM-T66, and the slowing as HM-T67, of [hosted-mode.md](../proposals/hosted-mode.md) Section 8.6 | OFR-015 | R-676 approves OFR-015; HM-T43 | Not started |
| OF12 | The text of the Terms, Privacy, Acceptable use, Refunds and DMCA pages, for counsel | OFR-067 to OFR-069, OFR-077, OFR-078 | R-676 approves OFR-067 to OFR-069 and OFR-078; counsel. OFR-077 is not approved: the part of the Acceptable use page that rests on it waits for OD-OFR4 | Not started |
| OF13 | The questions to DeepInfra: a service order, the current subprocessors, the SOC 2 report, where the GPUs run | OFR-076, OD-OFR4 | The operator sends them. OFR-076 is not approved: the reply to these questions feeds OD-OFR4 | Not started |
| OF14 | Remove the price and cost figures from shared-pool-hosting.md, hosted-mode.md and cloud-machines.md (R-434) | None | Nothing: the operator agreed (R-676, 2026-12-03) | Done (R-676): the figures are in the business plan |
| OF15 | A status page for the pool, the relay, the gateway and the site | OFR-081 | R-676 approves OFR-081; OD-OFR49 (decided) | Done for the parts that run (2026-12-18, R-901): `https://status.anima.ing`, Worker `anima-status` in `deploy/status/` of the private site repository (`main` `72d4214`), live since 04:45 UTC. Every 3 minutes it asks the hub door, the hub service of the pool, the website and the account pages, with no token, and keeps 90 days. The relay (pool T41) is not deployed and the gateway waits for OD-OFR4: each gets a part when it runs |
| OF16 | The support address and the response target in the documentation | OFR-080 | R-676 approves OFR-080; the operator set the target of Solo (OD-OFR40); the targets of Solo Plus and Team are not set | Not started |
| OF17 | Hub: the default of 14 days for raw metric samples and heartbeats on Solo and on a free hub (OFR-089, HM-D2), and the disk guard of a hosted hub: the warning at 80% and the delete of the oldest raw samples before the disk is full | OFR-089; HMD-017, HMD-018 | R-676 approves OFR-089 (OD-OFR22) and decides HM-D2 | Not started |
| OF18 | The export of OFR-090: one button on the account page of the site, after a fresh sign-in, that gives a full export of any hosted hub at any time and at no charge, also while a paid hub sleeps for a failed payment until the delete of day 30, with links in the emails of days 14 and 27; and the restore command of a self-hosted hub that takes that copy | OFR-090, OFR-017; HMD-051 | R-676 approves OFR-090 and HMD-051 (OD-OFR26) and decides what the download holds (OD-OFR27) and where it is offered (OD-OFR28). R-877 widens it to every hosted hub at any time, as a copy made at the press with the command of ROL-054 (private AC-D84) | Not started |

## 10. Work in the private repositories

The private plans own these tasks and their state. This list is the input to them; it is not a task record.
On 2026-12-03 the pool plan got them as AC-OF1 to AC-OF14 and the site plan as HUB-OF1 to HUB-OF12, on branches that are not merged.

**The pool service (`anima-cloud`).**

1. A second size, Solo Plus, with a reserved core; a change of size in place, and a change of plan with a move between the servers (OFR-010 to OFR-012; OD-OFR7).
2. CPU and memory of each hub to the usage record (OFR-013).
3. Daily backups to the storage of the account, the key store, and the restore drill (OFR-016 to OFR-018; OD-OFR10).
4. The storage service: the gateway, buckets or prefixes, keys, quotas, read limits and daily measures (OFR-021 to OFR-030, OFR-088).
5. The inference gateway, if OD-OFR2 chooses A (OFR-032 to OFR-041).
6. The usage kinds, the invoice lines and the cap (OFR-042 to OFR-044).
7. The plans of OFR-045, Team payment (OFR-046) and the failed-payment rules (OFR-047, OFR-048).
8. The byte count of the relay with T40 to T44 (OFR-015).
9. The stops for one account (OFR-082).

**The account site (`anima-site`).**

1. The plan choice with consent, monthly and yearly (OFR-052; HUB-C1).
2. Live Stripe: the account, Tax, the products, the Portal, the webhook, the wallet domains and the move to live (OFR-050 to OFR-058).
3. The warning emails and the delete job (OFR-056; HUB-T4 to HUB-T6).
4. The cap setting and the account page (OFR-042, OFR-070).
5. Teams as WorkOS organizations, and Enterprise SSO and directory sync (OFR-059, OFR-062).
6. The pricing page, the legal pages, the Enterprise form and the waitlist toggle (OFR-064 to OFR-072).
7. Mark HUB-D5 as decided by R-164.

## Not verified

- DeepInfra: whether an API key can make other keys; how to get the request identifier for the cost of one request; its SOC 2 report (the trust page answered 403); where its GPUs run.
- The storage allowance of 50 GB is a proposal to test, not a measured need.
- Which relay the live pool hubs use today.
- The capacity of the one pool host for more than a few hubs.
- Whether the sending of Cloudflare Email Service is generally available, its limits, how it tells the site of a bounce after the send, and the full list of its subprocessors (OFR-092).
