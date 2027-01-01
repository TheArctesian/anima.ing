---
kind: Proposal
state: Draft
evidence: Version 13 (2027-01-01) records OD-CVM6 (R-NEW-newserverbutton): the button "New server" on the Devices page. Version 12 (2026-12-31) adds CVM-034 to CVM-036 (tasks CVM-T6 to CVM-T8) and OD-CVM4 to OD-CVM6. Version 11 (2026-12-26) adds Microsoft Azure and Google Cloud to CVM-030 (R-971, task CVM-T5). Version 10 (2026-12-23) adds a new install command for a server that Anima ordered and that did not join (CVM-030, task CVM-T4). Version 9 (2026-12-23) adds CVM-033 (R-930, task CVM-T3): a person imports a server that the account has already. Version 8 (2026-12-23) adds CVM-031 and CVM-032 (R-929, task CVM-T2): the limits of an own cloud account, and servers that the hub deletes by itself. Version 7 (2026-12-23) adds CVM-030 (R-928, task CVM-T1): the hub keeps the account of the person, at six providers, and agents make and delete servers. It replaces CVM-025 to CVM-028. Version 6 records OD-CVM3 (R-676, 2026-12-03): CVM-029 is approved for its metered mode, which is built with the one cap of the account; its fixed mode waits until a machine that Anima.ing rents is approved. Version 5 adds CVM-029 (two billing modes for each rented machine, decided by R-676, 2026-12-03, not built) and OD-CVM2 (how a fixed machine acts, decided the same day). Version 4 records R-614 (OD-CVM1, 2026-12-02): CVM-025 to CVM-028 are approved as changed and not built. Version 3 adds items from the agent multiplexer sweep of 2026-11-28 (the vault note Ideas from Agent Multiplexers). CVM-001 to CVM-024 are not approved. 2026-11-18: CVM-008 is marked for re-planning, because R-196 withdrew the overload warning AIS-017. 2026-11-20: the section "Supply" was added; it adds no requirement.
---

# Proposal: cloud computers and GPU add-ons

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this plan (PLN-005).

From: the planning session of 2026-11-16. The operator asked to offer cloud VMs in a plan, so
a person without several devices can add a computer for a monthly fee, including a machine
with a good GPU (even an H100), as a wrapper around existing GPU rental, with a one-click
offer when a job can no longer run where it is.
Version: 12. Date: 2026-12-31. Version 12 adds several servers in one order (CVM-034, task CVM-T6), a shorter way to a new server (CVM-035, task CVM-T7) and a shorter connection (CVM-036, task CVM-T8), with OD-CVM4 to OD-CVM6. Version 11 adds Microsoft Azure and Google Cloud to CVM-030 (R-971, task CVM-T5). Version 10 adds a new install command for a server that Anima ordered (CVM-030, task CVM-T4). Version 9 adds CVM-033 (R-930, task CVM-T3). Version 8 adds CVM-031 and CVM-032 (R-929, task CVM-T2). Version 7 adds CVM-030, which replaces CVM-025 to CVM-028 (R-928, task CVM-T1).
Version 6 records OD-CVM3: CVM-029 is approved for its metered mode only. Version 5 adds CVM-029: each machine that Anima.ing rents to the person
is metered under the one cap of the account, or a fixed add-on outside it (R-676), and
OD-CVM2. Version 4 records R-614 (OD-CVM1): the route of the
person's own provider account (CVM-025 to CVM-028) is approved as changed, with Hetzner Cloud only
and `hcloud` on the person's computer only. Version 3 adds the section "The person's own provider
account" (CVM-025 to CVM-027) and the section "Open decisions" (OD-CVM1), from the agent multiplexer
sweep of 2026-11-28 (the vault note Ideas from Agent Multiplexers). Version 2 adds the section
"Supply (checked 2026-11-20)".
Status: the header of this document holds the state (PLN-020). History: Draft. CVM-034 to CVM-036 are asked by the operator (2026-12-31, in chat) and built (tasks CVM-T6 to CVM-T8), with checks that wait (HT-559, HT-560); their API text is accepted (R-1010, 2027-01-01); item 3 of CVM-035 waits for OD-CVM6. CVM-030 is approved (R-928, 2026-12-22) and built (task CVM-T1), with a check that waits (HT-517); Microsoft Azure and Google Cloud are approved (R-971, 2026-12-26) and built (task CVM-T5), with a check that waits (HT-531); CVM-031 and CVM-032 are approved (R-929, 2026-12-23) and built (task CVM-T2), with a check that waits (HT-518); CVM-033 is approved (R-930, 2026-12-23) and built (task CVM-T3), with a check that waits (HT-519); CVM-030 replaces CVM-025 to CVM-028 (R-614), which are not in the application; CVM-029 is decided (R-676, 2026-12-03); its metered mode is approved and is built with the one cap of the account, and its fixed mode is not approved (OD-CVM3); CVM-001 to CVM-024 are not approved.
Map: [work-plan.md](../work-plan.md), category Use, and the rented-resource rules (ETH-006,
ETH-007). It also serves jobs and the "Needs attention" list. A rented computer can take a
machine profile ([machine-profiles.md](machine-profiles.md)) and can keep a bot running when
the operator's own computer is off.
Identifiers: CVM-001 to CVM-036, OD-CVM1 to OD-CVM6.

## Problem

Anima is built around machines the operator already has. A person with one laptop cannot add
a second computer in one click. When a job needs more memory, more disk or a larger GPU than
those machines have, the product has no next step inside Anima.ing.

People in industry already rent GPUs from AWS, Azure, Google or a neocloud. The product
should not pretend to be a new cloud. It should be a wrapper: one click, the machine joins
the operator's network, and it looks like any other device.

Bedrock and Azure Foundry rent models, not machines, so they are not the comparison. The
comparison is GPU rental, for example RunPod or Lambda, and ordinary cloud computers, for
example Hetzner Cloud.

## Recommendation

Offer the add-on in two parts:

1. **Monthly machines from Hetzner first.** Hetzner's terms already allow Anima.ing to let a
   customer use a machine that it rents. A mid-size cloud computer with a
   monthly price is the first product.
2. **GPUs by the hour later**, and only after a written reseller agreement. A full-time H100
   costs a large amount each month if it stays on, so GPU add-ons must be billed by the
   hour with automatic shutdown, never as a flat monthly fee.

The rented computer installs the daemon on first boot, joins Headscale, and becomes an
ordinary device. The "this job cannot run here" offer belongs on the existing "Needs
attention" list or on the failed job. It names what is missing, suggests the operator's own
machines first, and is limited to one offer a week for the same cause. It must never pitch
more machines to a person who is already over the overload warning (AIS-017, withdrawn by R-196; see CVM-008).

## Prices

The supplier prices, the suggested Anima.ing prices and the margins are in the business plan,
outside this repository (R-434). The vault notes Cloud Machines Finance and Cloud Computer
Pricing Model hold them. The suggested prices are a starting point for a ruling. They are not
published prices. RunPod's Secure Cloud (its reliable data centres) is the cost basis for GPUs.
Community Cloud is cheaper and less reliable; do not use it as the cost basis. AWS, Azure and
Google Cloud prices are a comparison only.

## Providers and resale

| Provider | Resale | Role in this draft |
| --- | --- | --- |
| Hetzner | Terms already allow Anima.ing to let a customer use a machine that it rents | First provider, for monthly computers and for storage |
| RunPod | Resale only with written consent, through its reseller programme | First candidate for GPUs, after that consent |
| Lambda | Bans reselling | Do not use |
| Vast.ai | Bans reselling | Do not use |
| AWS, Azure, Google Cloud | Need a formal partner programme | Not a supplier (operator, 2026-11-20). Their prices are a comparison only. |

Anima.ing must not start a GPU add-on on a provider that forbids resale.

## Supply (checked 2026-11-20)

The operator said on 2026-11-20 to think about supply first: which supplier has the machines,
whether its terms allow resale, what it costs, and how many Anima.ing can get. This section
records what four research passes found on the suppliers' own pages on that day. It adds no
requirement. It does not change the prices of the section "Prices"; see "What changed" below.

Operator direction of the same day:

- AWS, Azure and Google Cloud are not to be suppliers. Their prices are a comparison only.
- Mac computers are left out of the offer for now. The findings are kept below.

### Three supply routes

1. **Rent and resell.** No money first, a thin margin, and the terms of the supplier must
   allow it.
2. **Run our own software on rented machines.** Databases, sandboxes and application hosting.
   The margin is here, and the cost is our own operations work.
3. **Own the hardware.** Found worth it only for Mac computers.

### The supply map

| Product | Supplier | Resale | Cost to Anima.ing | State |
| --- | --- | --- | --- | --- |
| Linux, small and always on | Hetzner Cloud CPX22 (2 vCPU, 4 GB) | Allowed by the standard terms | In the business plan | Ready |
| Linux, larger | Hetzner Cloud CCX33 (8 dedicated vCPU, 32 GB) | Allowed | In the business plan | Ready; stock not confirmed |
| Linux, for minutes or hours | Hetzner Cloud, by the hour, one hour minimum | Allowed | In the business plan | Ready; a new account has a low machine limit |
| Sandboxes | Hetzner dedicated servers, divided by the pool service | Allowed | In the business plan | Our own work |
| PostgreSQL | PostgreSQL with pgBackRest, and Patroni for a standby, on Hetzner | The licence allows a paid hosted service | In the business plan | Our own work |
| Cache | Valkey on Hetzner | The licence (BSD-3) allows it | A part of a machine | Our own work |
| Object storage | Hetzner Object Storage | Allowed | In the business plan | Ready; 100 buckets for each account |
| More disk | Hetzner volumes | Allowed | In the business plan | Ready; Hetzner snapshots do not include volumes |
| Windows Server | Vultr (a licence fee for each vCPU) or OVHcloud | Needs written permission (Vultr) or the partner programme (OVHcloud) | Machine and licence | Agreement first |
| GPU | RunPod or Hyperstack | Needs a signed reseller agreement | In the business plan | Agreement first |
| Mac | Own Mac mini computers in a data centre | They are ours; Apple must be told first | In the business plan | Left out for now |

### Who allows resale

| Kind | Allowed by the standard terms | Only with an agreement | Forbidden |
| --- | --- | --- | --- |
| Linux | Hetzner (§7.1 of its terms). DigitalOcean (§4.4, to confirm for whole machines) | Vultr, OVHcloud | Scaleway, Latitude.sh, AWS |
| GPU | DigitalOcean, Hetzner. Nebius has no ban; ask for it in writing | RunPod, CoreWeave, Hyperstack, GMI Cloud | Lambda, Vast.ai, Crusoe, Voltage Park, TensorDock, Together, SF Compute |
| Data services | Hetzner Object Storage | Neon, Tigris, Wasabi (platform or partner programmes) | Supabase, Upstash, Redis Cloud, Cloudflare R2 |
| Mac | — | Scaleway and Flow (no ban found; ask) | MacStadium |

Each supplier makes the reseller responsible for all that its customers do. Prepayment, a
card check and a spending cap (CVM-009, CVM-010, CVM-014) must be in place before the first sale.
This cap is part of the one spending cap of the account (OD-OFR5 of [hosted-offering.md](../plans/hosted-offering-plan.md), decided by R-676, 2026-12-03). A machine in the fixed mode of CVM-029 is outside it.

### What changed since version 1

- **Hetzner is the only Linux supplier whose terms plainly allow resale.** Each "Ready" row of
  the map is on Hetzner. A second Linux supplier needs an agreement.
- **Hetzner raised prices on 1 April and 15 June 2026**, and its cheapest plans (CX, CAX) show
  as not available for new orders. The suggested monthly price of a cloud computer must be
  calculated again from today's figures before it is used.
- **A new Hetzner account has a machine limit.** Hetzner raises it only after one month and a
  paid invoice. Ask early.
- **Hetzner is not a supplier of GPUs by the hour**: a GPU server has a setup fee of about one
  month.
- **The margin of plain GPU resale is thin**: the research estimate is in the business plan. It is lower
  after card fees, idle minutes and fraud. It is not a
  figure from a supplier.
- **A small PostgreSQL costs Anima.ing much less than the market price**. This does not include our own engineering and on-call time.

### Software that must not be used for a hosted service

- MinIO community edition: the repository was archived on 2026-04-25 and gets no security
  corrections. Use Garage or SeaweedFS if Anima.ing runs object storage itself.
- Dragonfly and Redpanda: their licences forbid a hosted cache or queue service.
- Redis 7.4 to 7.8: the licence forbids it. Redis 8 allows it under AGPLv3; Valkey is simpler.

### Windows

A supplier can rent Windows Server with its licence. No supplier can supply a licence for
Windows 10 or 11 as a hosted machine. Anima.ing can offer Windows Server with the desktop,
not Windows 11. No page says in writing that the licence of a supplier covers the customers of
a reseller; get that in writing first.

### Mac (left out for now)

- Apple's macOS licence allows the lease of a whole Mac to one customer for at least 24 hours,
  for developer work only (builds, signing, tests). One Mac cannot be divided between
  customers. The lessor must tell Apple first, and each customer must accept the macOS licence.
- To own Mac mini computers in a data centre pays back in about 7 to 13 months against rent.
- MacStadium forbids resale. Hetzner no longer has Mac computers. Stock is low at small hosts.

### Recommended order of supply

1. Build the first offer from the rows "Ready" and "Our own work": Linux machines, sandboxes,
   PostgreSQL, cache and object storage, all on Hetzner.
2. At the same time start three agreements, because each takes weeks: a second Linux supplier
   (Vultr or OVHcloud), a GPU reseller agreement (RunPod or Hyperstack), and a higher machine
   limit at Hetzner.
3. Windows Server follows the second Linux supplier. Mac waits for a decision of the operator.

### Not verified

- No supplier has confirmed resale to Anima.ing in writing. For Hetzner this document relies
  on its published terms.
- Whether Hetzner's CCX plans can be ordered today: Hetzner's page and a third-party article
  disagree.
- Hetzner's volume price and its default machine limit.
- The commercial terms of each reseller programme; none is published.
- How often GPUs are sold out.
- Scaleway, Vultr (terms), Fluidstack and some other pages refused the research, so some of
  their figures are from search results.
- Euro and dollar figures were not converted.

### Sources

- Hetzner: [terms](https://www.hetzner.com/legal/terms-and-conditions/),
  [cloud prices](https://www.hetzner.com/cloud/regular-performance/),
  [price change](https://www.hetzner.com/pressroom/standardization-and-price-adjustment-of-our-server-products/),
  [object storage](https://www.hetzner.com/storage/object-storage/),
  [GPU servers](https://www.hetzner.com/dedicated-rootserver/matrix-gpu/).
- Linux: [Vultr use policy](https://www.vultr.com/legal/use-policy/),
  [Scaleway instance terms](https://www-uploads.scaleway.com/Conditions_Particulieres_Instances_v07042026_1db2d811d7.pdf),
  [Megaport agreement, used by Latitude.sh](https://www.megaport.com/legal/global-services-agreement/),
  [DigitalOcean terms](https://www.digitalocean.com/legal/terms-of-service-agreement).
- Windows: [Microsoft SPLA guidance](https://www.microsoft.com/licensing/guidance/SPLA),
  [Vultr Windows](https://www.vultr.com/servers/windows/).
- GPU: [RunPod terms](https://www.runpod.io/legal/terms-of-service),
  [RunPod prices](https://www.runpod.io/pricing),
  [Hyperstack prices](https://www.hyperstack.cloud/gpu-pricing),
  [NexGen Cloud channel programme](https://www.nexgencloud.com/channel-partnerships),
  [Nebius agreement](https://docs.nebius.com/legal/agreement),
  [Lambda terms](https://lambda.com/legal/terms-of-service), [Vast.ai terms](https://vast.ai/terms).
- Data services: [PostgreSQL licence](https://www.postgresql.org/about/licence/),
  [Redis licences](https://redis.io/legal/licenses/), [Valkey](https://github.com/valkey-io/valkey),
  [MinIO](https://github.com/minio/minio), [pgBackRest](https://github.com/pgbackrest/pgbackrest),
  [Tigris partner programme](https://www.tigrisdata.com/docs/partner-integrations/).
- Mac: [macOS licence](https://www.apple.com/legal/sla/docs/macOS27.pdf),
  [MacStadium terms](https://docs.macstadium.com/docs/billing-legal).

## Requirements

- **CVM-001.** Anima.ing may offer a rented computer as an add-on. The computer must install
  the daemon on first boot, join the customer's Headscale network, and become an ordinary
  device.
- **CVM-002.** Monthly always-on machines come first, from Hetzner.
- **CVM-003.** GPU machines come later, billed by the hour, and only after a written reseller
  agreement with a provider that permits resale.
- **CVM-004.** A GPU add-on must never be sold as a monthly plan. The client must show a
  daily cost if the machine stays on, for example the cost of a day for an H100 at the
  suggested price.
- **CVM-005.** When a job cannot run on the machines the customer already has, the "Needs
  attention" list or the failed job may offer a rented computer. The offer must name what is
  missing and compare it with a named existing machine, for example "needs 80 GB of video
  memory, studio has 24 GB".
- **CVM-006.** The offer must list the customer's own machines first (ETH-006). A rented
  computer is a later choice.
- **CVM-007.** At most one offer a week for the same cause. The offer is not a banner, and it
  must not appear during a remote session.
- **CVM-008.** Re-planning (R-196): the overload warning AIS-017 is withdrawn, so this requirement has no source now. The text was: "The offer must not appear when the overload warning (AIS-017) is already on." [NEEDS CLARIFICATION: what replaces the condition: a count of agents that wait for the operator from the idea `agent-state-hooks` after version 1 of [agent-tools-as-extensions.md](agent-tools-as-extensions.md) (OD-AXT10), a limit that the operator sets, or no condition.]
- **CVM-009.** GPU time is prepaid. A machine that would spend more than the prepaid balance
  must not start.
- **CVM-010.** The customer must set a spending cap before the first start of a billed
  machine.
- **CVM-011.** A GPU machine must stop after 30 minutes idle by default. The customer can
  change this limit.
- **CVM-012.** Removing a rented machine must wipe its disks. The customer must confirm the
  wipe.
- **CVM-013.** Mining and similar abuse are banned. A machine used for them must be stopped
  and removed.
- **CVM-014.** A card must pass a bank check (for example 3-D Secure or a similar issuer
  check) before the first GPU start.
- **CVM-015.** Anima.ing's own control plane, not the customer's hub, creates, starts, stops
  and destroys rented machines (see ETH-007 below). The hub only sees the machine as a
  device once it has joined. The control plane is the cloud service in the private repository
  `anima-site` on Vercel, with its API at `cloud.anima.ing` (operator, 2026-11-16; see fact 5 of
  [hosted-mode.md](hosted-mode.md)). Its design is the note "Hosted Architecture" of the business
  vault (HCL-001 to HCL-036). It is not approved and it is not in this repository.
- **CVM-016.** Enrolment of a rented machine must not depend on a 15-minute code alone
  (MET-012). Use a method that survives a slow start: a one-time join token with a longer
  limit that is bound to that machine, or a repeatable enrolment that the control plane
  drives.
- **CVM-017.** Optional storage, for example 10 TB, may be offered as a monthly add-on. It
  uses a Hetzner Storage Box or an equivalent, and is attached only to the customer's
  machines.
- **CVM-018.** A private machine that Anima.ing rents for one customer, and that joins only
  that customer's network, is not a "public compute network" under CMP-003. The wording of
  CMP-003 should say so. The machine must not join any other customer's network.

## Two ways to pay for cloud computers (operator direction, 2026-11-16)

The operator wants two options, like a model provider's flat plan next to its pay-per-use API:

1. **Pay per use.** The customer pays for each computer by the hour while it exists, from a
   prepaid balance, with the same cap and idle stop as GPUs. Hetzner's cloud servers are billed
   by the hour up to a monthly cap (to check against current Hetzner terms), so the cost
   follows use.
2. **A flat subscription.** One monthly price. The customer can start as many cloud computers as
   they want, within fair-use limits, and Anima.ing carries the risk that some customers use
   more than the price covers.

- **CVM-019.** Cloud computers (not GPUs) can be paid per use: billed by the hour from a prepaid
  balance, under the spending cap of CVM-010 and an idle stop that the customer sets.
- **CVM-020.** A flat cloud subscription may be offered. It allows any number of cloud computers
  of the sizes it names, within the fair-use limits of CVM-021. The price is to be set from the
  finance model (see Needs).
- **CVM-021.** The flat subscription must publish its fair-use limits in plain words before
  purchase: for example the most computers running at once, the largest size, and the total
  computer-hours a month (figures to decide). Past a limit, new computers start on pay per use
  only if the customer has turned that on; otherwise they wait. A running computer is never
  stopped mid-task for passing a limit; the next start waits instead.
- **CVM-022.** GPUs are never part of the flat subscription. They stay prepaid and hourly
  (CVM-003, CVM-004, CVM-009), because one H100 that is left on costs a large amount each month.
- **CVM-023.** The client must show the customer their use against the subscription's limits,
  in the same gauge style as hosted hubs ([shared-pool-hosting.md](shared-pool-hosting.md)), and
  suggest pay per use when they use little, or the subscription when pay per use would cost more.
  This suggestion follows the one-a-week rule of CVM-007.
- **CVM-024.** When a customer reaches their monthly pay-per-use spending cap (CVM-010,
  CVM-019), Anima.ing must not cut service off silently. Machines that are already running keep
  running to the end of their current task or until the customer stops them. Only new starts are
  held. The client must show a clear notice, framed as a security control and not as a billing
  error. It must say that a safety limit stopped further machine starts, and that the limit
  exists to protect the customer from surprise bills and from abuse of their account, for
  example a leaked key starting machines. The notice must give an explicit way forward: raise
  the cap, remove it, or contact support for help. Raising or removing the cap must need the
  same sign-in check as other account security changes. The same notice must also go by email or
  push to anyone who has turned on alerts, so a bot or job that was waiting on a start does not
  fail without anyone knowing.
- **CVM-029.** Decided (R-676, 2026-12-03). The metered mode is approved and is built now, with the one cap of
  the account; the fixed mode waits until a machine that Anima.ing rents is approved (OD-CVM3). When the person rents a machine from
  Anima.ing, the person must choose one of two billing modes for that machine:
  1. **Metered, the default.** The hours of the machine count toward the one cap of the account
     (OFR-042 of [hosted-offering.md](../plans/hosted-offering-plan.md)). At the end of the grace period the
     machine stops like other paid use, unless automatic billing is on. Before the machine is made,
     the client must show which share of the cap one full month of the machine uses.
  2. **Fixed, always on.** A set monthly price, as its own line on the monthly invoice of the account.
     The machine is outside the cap and never stops for the cap.
  The fixed mode is a price for one machine. It is not the flat subscription of CVM-020. A fixed
  machine must act as follows (OD-CVM2): a failed payment still stops it, and it sleeps with the other
  paid use and keeps its disk until the delete on day 30 (OD-OFR9 of [hosted-offering.md](../plans/hosted-offering-plan.md));
  a change of mode takes effect at the start of the next billing month; the warnings at 80% and 100% of
  the cap show fixed machines apart from the cap.

Risks of the flat subscription:

- A few heavy users can cost more than the price. The fair-use limits and the start limit for
  new accounts are the control; Accounting must model how many heavy users the price can carry.
- "As many as you want" invites crypto mining and resale. CVM-013 still applies, and the
  subscription must forbid resale of the machines.
- The concurrency limit needs a hard check in the control plane (CVM-015), not only in the
  client.

## The person's own provider account (CVM-030, R-928)

Source: the agent multiplexer sweep of 2026-11-28 (the vault note Ideas from Agent Multiplexers, a
bet). CVM-025 to CVM-028 were approved as changed by R-614 (OD-CVM1, 2026-12-02). CVM-030 replaces them
(R-928, 2026-12-22), and task CVM-T1 builds it. This is a third route beside the two ways to pay: the person rents the machine in
their own account at a provider, and Anima.ing rents nothing. R-294 (OD-THR26) already puts the own
account of the person first for a machine that an agent asks for (THR-084 of
[agent-threads.md](agent-threads.md)); this route is its mechanism. It does not need the control
plane of CVM-015, which stays for the routes in which Anima.ing rents the machine. ETH-007 and OD-W1
bring the key of a rented resource through the hub (SCR-006, JOB-010, VLT-007), so this route uses
only the CLI tool's own context on the person's computer (see "Conflicts that need a ruling").

- **CVM-025.** Replaced by CVM-030. It was: Approved as changed (R-614, OD-CVM1). A person can add a cloud machine
  from their own Hetzner Cloud project. The client runs `hcloud` on the person's computer, with a
  context that the person made in `hcloud` (`hcloud context create`). Anima.ing, the hub and the
  client keep no token of the project, and no MCP tool takes one (MCP-004). In this version no job
  runs `hcloud`, because a job would need the hub to open the token (JOB-010, VLT-007). The hub
  never calls the provider. After the machine joins, it is a device like any other (ETH-007,
  USE-004). Hetzner is the provider because each "Ready" row of the supply map is Hetzner and AWS,
  Azure and Google Cloud are not suppliers (operator, 2026-11-20), not because of CVM-002, which is
  about resale. Each other provider needs its own ruling, and AWS, Azure and Google Cloud are not
  offered.
- **CVM-026.** Replaced by CVM-030. It was: Approved as changed (R-614, OD-CVM1). Before the first machine, the client
  runs `hcloud server list -o json` on the person's computer. It gives one sentence from a fixed
  list: "Hetzner refused this token", "This token cannot reach the project", "Hetzner did not
  answer" or "The check passed. It cannot tell whether the token may create machines." The client
  shows none of the output of `hcloud`, because it can hold account data, and writes none of it to a
  log (LOG-007).
- **CVM-027.** Replaced by CVM-030. It was: Approved as changed (R-614, OD-CVM1). Just before `hcloud server create`,
  the client makes an enrolment code of MET-012 for a new device and passes the cloud-init user data
  through standard input (`--user-data-from-file -`), never as an argument. It always gives
  `--ssh-key`. The machine is made from a stock image, never from a snapshot of an enrolled machine:
  a copy of an enrolled machine is refused by MET-049 of the [design
  specification](../spec/design-spec.md) and must be added as a new device. When the code expires
  before the machine joins, the client says "The machine did not join in 15 minutes" and offers
  "Remove machine". A short-lived machine joins the VPN with the ephemeral key of VPN-024. Removal
  is one action in the client: it asks for the typed name of the machine (the tier `name` of
  UI-033), runs `hcloud server delete <id>`, and then deletes the device on the hub, which ends its
  daemon token. The client says: "Hetzner, not Anima, deletes the disk. Snapshots and backups of
  this machine at Hetzner are not removed." No agent and no MCP tool can confirm the removal.
- **CVM-028.** Replaced by CVM-030. It was: Approved (R-614, OD-CVM1). Removal and cost with no holder of the key.
  Each machine gets the label `anima.ing/device=<device id>` (`--label`), and the client lists and
  removes only machines with that label. The client shows the size of each machine and its hourly
  price from its last read, and says: "Anima cannot stop or remove this machine while this computer
  is off. Hetzner bills it until you remove it." For these machines, the removal of THR-081 when the
  hub cannot be reached does not apply, and the cap of THR-078 is a limit on the number of labelled
  machines that the person sets (default 1): the client refuses a new machine at the limit. When an
  agent asks for a machine and the own account comes first (R-294), the person is always asked, and
  the client of the person runs `hcloud`; the default of THR-079 (no question inside the allowance)
  does not apply, because an own account has no allowance.

- **CVM-030.** Approved (R-928, R-971). A person connects their own account at Hetzner Cloud, DigitalOcean, Vultr,
  Amazon Web Services, Microsoft Azure, Google Cloud, OVHcloud or Proxmox VE. Anima then makes and deletes servers in it.
  1. The hub checks the credentials at the provider and keeps them sealed (SEC-003). No answer, log line, event or audit
     entry holds them (LOG-007). Only a person connects or disconnects an account: no API key and no MCP tool can
     (D-23, MCP-004).
  2. The hub makes a server from a stock image with user data that holds a one-use install code (MET-012). The first
     boot installs the newest signed release (ROL-010). The server joins the link and becomes a device.
  3. The hub writes the order before it sends it. When the provider gives no answer, the hub looks for the server by
     its name. It never sends a second order. A server that does not join in 30 minutes is marked as failed, with the
     reason, and can be deleted. Only a person can then get a new install command for it, as for an import (CVM-033), and has
     30 minutes to run it on the server. The hub gives none while Anima installs the server, because a new code ends the
     one that the server uses. The price, the automatic delete and the time of the order stay.
  4. A delete needs the exact name. The hub first compares the name at the provider, then deletes the server and its
     disk there, then revokes the link device and removes the device. When the provider refuses, nothing is removed.
  5. An API key needs the permission `CLOUD_SERVERS` to read the accounts and to make and delete servers. The MCP tools
     do the same with that permission and only in the tool set `cloud`. They tell the agent to give the price to the
     person and to get a yes first. This is an instruction to the agent, not a wall: a key with the permission can spend money.
  6. The client and the command show the price before an order, when the provider gives it.
  7. To disconnect an account forgets the credentials and the list. The servers stay at the provider and in Devices.
- **CVM-031.** Approved (R-929). An own cloud account has two limits: the price of a month of its servers,
  and their number.
  1. A new account has a limit of 10 servers and no monthly limit. Only a person changes a limit: no API key and no
     MCP tool can (D-23), because a higher limit lets an agent spend more.
  2. The limits apply to each order, also to the order of a person. The hub refuses the order before it asks the provider
     to make the server. Two orders at the same time cannot pass a limit together.
  3. The month is the sum of the prices at the order, before tax, of the servers that Anima made and that exist. An hourly
     price counts as 730 hours. A server on own hardware (Proxmox VE) counts as 0. A deleted server counts until the end
     of its started hour, because providers bill a started hour.
  4. With a monthly limit, the hub refuses a server whose price the provider does not say. A provider with no
     prices takes no monthly limit. Beside the sum, the hub shows how many servers have no known price. The currency of
     an account stays while a limit or a price of a server is in it, and a price in a different currency counts as not known.
  5. Not in the sum: tax, traffic, addresses and disks that the provider bills apart, and servers that Anima did not make. The
     limit is on what Anima orders. It is not a limit on the bill of the provider.
- **CVM-032.** Approved (R-929). The hub can delete a server by itself.
  1. The order can give a time (1 to 8760 hours), an idle rule (30 to 4320 minutes), or the two. The first that comes
     applies. With neither, the server stays until a person or an agent deletes it. An agent can choose this at the order. Only a
     person can change it later (D-23).
  2. A server is idle when each minute of the period used less than 5 percent of the processor, and it has no open session,
     no job and no agent thread that works or waits for a person. When more than one minute in ten has no reading, the
     server is not idle: a server that the hub does not see is never deleted by the idle rule. The period starts again when the rule changes.
  3. A server that only waits for visitors is idle too. The client, the command and the MCP tool say this.
  4. The delete is the one of CVM-030: at the provider, on the link and in Devices. When the provider refuses,
     nothing is removed. The hub shows the reason, writes one event and tries again each 10 minutes.
  5. After the disconnect of an account the hub has no credentials, so no server of it is deleted by itself.
- **CVM-033.** Approved (R-930). A person imports a server that the account has already.
  1. The hub lists the servers of the account that are not in Anima. An API key with `CLOUD_SERVERS` and the MCP tool
     can read this list. Only a person imports a server or takes it out of the list again (D-23): an import gives the
     hub the power to delete a server that Anima did not make, and its install code is a secret (MCP-004).
  2. When exactly one device has the public address of the server, the server becomes that device and nothing is installed.
     Otherwise the hub gives one line to run on the server and a one-use install code beside it. The line does not hold
     the code, and the script asks for it. Only the computer that used an install code of the server becomes
     its device: a different computer with the same name does not. This applies to a server of CVM-030 too. A person can get a new code while the server did not join. When the server
     became a device by another way, it becomes that device and there is no code. When a different computer took the name
     on the link, the hub refuses and says to import the server again with a different name. A delete of the server
     takes only the device of that server off the link. A device that a server in the list is already does not count
     for another server, because providers give a freed address to a new server; the same server in a second account
     keeps its device.
     The hub knows the address of a device from its host and from the interfaces that it reports. Amazon Web Services
     keeps the public address outside the server, and Proxmox VE gives none, so a device there can stay unknown to the import.
  3. The line works for root and for a user with `sudo`, on x86 Linux with systemd. It checks the script of the newest
     signed release against the SHA-256 of the hub's own copy, makes the user `anima` and installs for that user. When
     the release has a different script, the hub gives no line and says why.
  4. The import changes nothing at the provider. The name there stays; the name in Anima is a host name of its own.
  5. An imported server does not count against the limits of CVM-031, because Anima did not order it.
  6. Only a person deletes an imported server or sets its automatic delete. The delete is the one of CVM-030, and the hub
     compares the name that the server had at the provider at the import. To take it out of the list keeps the server
     and the device.
- **CVM-034.** Asked by the operator (2026-12-31, in chat); the API text is accepted (R-1010). A person or an agent makes several
  servers of one kind in one order.
  1. One order has 1 to 10 servers. They have the same account, place, image, size, SSH keys and automatic delete. Their names
     come from one base name with a number: `web-1`, `web-2`. The hub takes the lowest numbers that are free in Anima and on the link.
  2. Before the order, the hub gives a plan: the names, the price of each server, and the exact total of a month before tax. The
     person confirms that total one time. The hub refuses the order when its price is not the confirmed price any more. When the
     provider gives no price, the client, the command and the tool say so and confirm the number of servers.
  3. The hub checks the limits of CVM-031 for the whole order before it makes the first server. An order that passes a limit makes
     nothing. When the account has no monthly limit, the client and the command suggest one.
  4. The hub writes the whole order before it sends a server. It sends each server one time. When the provider refuses a server, the
     order goes on and shows the reason beside that name. When the provider gives no answer for a server, the hub looks for that
     server by its name (CVM-030) and sends no more of the order.
  5. The plan gives the order its ID. The same order with the same ID makes nothing more. The ID can start an order for one hour.
  6. "Try again" orders only the servers that the provider refused or that the hub did not send, at the confirmed price. A server
     that was sent is never sent again.
  7. The limit of 10 orders a minute counts each server.
- **CVM-035.** Asked by the operator (2026-12-31, in chat). A person finds the function without a search.
  1. Before an account is connected, the page says what the person can do after it.
  2. When an account is connected, "New server" opens at once with that account.
  3. "New server" is in the places where a person looks for a new device. A new place on an approved screen needs the approval of
     its mockup first (PLN-019).
  4. "New server" starts with values that a person can order as they are: a free name, the place nearest to the time zone of the
     computer that sells a server now, the cheapest size with 2 GB of memory, and the newest Ubuntu with long support, or the newest
     Debian. The next order of the account starts with the place, the size, the system and the SSH key of the last one. These choices
     stay on the computer. The number of servers and the automatic delete always start at one and at "Never": the first costs money
     and the second deletes a disk, so a person chooses them each time. No value is ordered before the person sees the price and presses
     the one button.
  5. A person chooses with pictures and not in a column of fields (operator, 2026-12-31, in chat: "Icons and buttons please"). The
     place is a pin on the globe of Devices, or one of the three nearest places. The size is one of three cards with the processor, the
     memory, the disk and the price. The system is its mark. The name and the number are in one line. The automatic delete and the SSH
     key are buttons that open their choices. "All" gives each other place, size and system. The price of the whole order and its button
     stay in view. A way to a different page looks like a button.
- **CVM-036.** Asked by the operator (2026-12-31, in chat); the API text is accepted (R-1010). To connect an account takes as few steps as
  the provider permits.
  1. For each provider the hub gives the exact page, the exact names of the rights and, where the provider has a shell, one command
     that makes the credentials with only those rights.
  2. The person pastes what the provider showed, as it is. The hub finds the values in the text and tests them at once. It names a
     value that is not there, and never repeats the text (LOG-007). The separate fields stay for a person who has them.
     `anima cloud account connect` shows the page, the rights and the command, and takes the text with `--pasted PATH`, or `-` for
     standard input. No MCP tool connects an account (MCP-004).
  3. A sign-in with an approval page of the provider is a separate decision (OD-CVM5).
  4. A form with a region starts with the region nearest to the time zone of the computer. It never starts with a region that a new
     account must turn on first. The command for Proxmox prints the address too, so nothing is typed when the hub is in the same network.

### The build (CVM-T1, 2026-12-23)

- **Where.** The crate `crates/providers/cloud-servers` speaks to the providers. The hub domain is
  `crates/hub/src/fleet/cloud_servers`. The commands are `anima cloud account` and `anima cloud server`. The client has
  "Add device", "New server in your cloud", on each platform, and "New server" on the Devices page (CVM-035). Since task IT-1 of
  [extensions-plan.md](../plans/extensions-plan.md) the accounts are in Settings > Integrations (ITG-011).
- **The size.** Only x86 types are offered, because the daemon is released for `linux-x86_64`.
- **Limit.** The hub sends at most 10 orders a minute. CVM-031 adds the limits of an account.
- **What stays on the machine.** Cloud-init and the metadata address of the provider keep the user data with the
  install code. The code works once, so it is of no use after the join.
- **Amazon Web Services.** The list of types and the image releases are fixed in the code. The prices come
  from the price list of AWS (CVM-T2) and need the permission `pricing:GetProducts`; without it the hub shows no price. The disk of 30 GB is
  not in the price. The account needs a default network with public IPv4 addresses.
- **Microsoft Azure.** An account is one region of a subscription. The person makes an app registration with the role Contributor
  on the subscription. Each server gets a resource group of its own, with its disk, address and network. A delete removes the
  whole group, and the hub refuses it when the group holds something that Anima did not make. Azure makes no server without an SSH key:
  when the person selects none, the server gets the public half of a key that nobody keeps, and port 22 is closed to the internet.
  The prices come from the public price list. The address and the disk of 30 GB are not in the price.
- **Google Cloud.** An account is one region of a project. The person makes a service account with the role Compute Instance Admin (v1)
  and gives its JSON key. The project needs the Compute Engine API and a default network. The prices need the Cloud Billing API;
  without it the hub shows no price. The address and the disk of 30 GB are not in the price. A server gets no service account.
- **Azure and Google Cloud.** Only Ubuntu, only x86_64, and at most 16 cores. The hub asks the provider which images it has now.
- **Not built.** Resize, power, snapshots, load balancers, setup profiles, and the import of an ARM server.

| Task | What | State |
| --- | --- | --- |
| CVM-T1 | Servers in the person's own cloud accounts (CVM-030) | In progress. Built on the branch `cloud/own-hetzner`; the check on real accounts is HT-517 |
| CVM-T2 | A monthly limit and a most number of servers for each own cloud account, a time or an idle rule that deletes a server, and the prices of Amazon Web Services (operator, 2026-12-23, in chat: "Build them") | In progress. Built on the branch `cloud/own-limits`, on top of CVM-T1; the check on real accounts is HT-518 |
| CVM-T3 | The import of servers that an own cloud account has already (CVM-033; operator, 2026-12-23, in chat: "build the import of existing servers next") | In progress. Built on the branch `cloud/own-import`, on top of CVM-T2; the check on a real account is HT-519 |
| CVM-T4 | A new install command for a server that Anima ordered and that did not join (CVM-030; operator, 2026-12-23, in chat) | In progress. Built on the branch `cloud/own-install-code`, on top of CVM-T3; the check on a real account is step 10 of HT-517 |
| CVM-T5 | Microsoft Azure and Google Cloud as providers of the person's own cloud accounts (CVM-030, R-971) | In progress. Built on the branch `cloud/own-azure-google`, on top of CVM-T4; the check on real accounts is HT-531 |
| CVM-T6 | Several servers in one order: hub, command, MCP tools and client (CVM-034) | In progress. Built on the branch `feat/own-cloud-several`; the API text is accepted (R-1010); the check on a real account is HT-559 |
| CVM-T7 | A new server that is easy to find and quick to order (CVM-035) | In progress. Items 1, 2, 4 and 5 are in `dev`; item 3 is built on the branch `feat/new-server-button` (R-NEW-newserverbutton) |
| CVM-T8 | A shorter connection of an account (CVM-036) | In progress. Built on the branch `feat/own-cloud-several`; the API text is accepted (R-1010); the check on real accounts is HT-560 |

Evidence. Omnara lets a person connect the account of a sandbox provider and make a pool of
machines from it (`docs/machines/pools.mdx@2ef7f95:12-15`). It gives each failure of the check of
the key as one plain sentence (`internal/machinepool/manager.go@2ef7f95:754-850`, for example
lines 814 and 845). Its licence is Apache-2.0. This is an idea, with no copy: Omnara keeps the key
of the account, as CVM-030 does and CVM-025 did not. Checked 2026-12-02 (R-614): `hcloud` v1.70.2 (MIT), read offline: `server create` takes
`--user-data-from-file -`, `--label` and `--ssh-key`; `server delete` asks nothing; no command reads the
rights of a token. Fleet's Hetzner guide (MIT) shows cloud-init done at about 95 seconds
(`articles/deploy-fleet-on-hetzner-cloud.md@99425786:687`). Checked 2026-12-22 with `hcloud` v1.72.1 against
a local copy of the API: each failure ends with status 1 and the code of the API in brackets, for example
`(unauthorized)`; `--datacenter` is gone and `--location` is its replacement. Not verified: whether the scopes of a token can be read, whether `server delete` removes snapshots,
backups, volumes and addresses, whether Hetzner sets a root password with no SSH key, and whether the
terms of Hetzner allow a third-party client to do this.

### The steps from no account to an ordered server (CVM-035 and CVM-036, counted 2026-12-31)

Counted from the page of the provider in Integrations to the order of one server, only the steps in Anima. "Before" is `dev` at
`2489580b1f`. The steps at the provider are in the form; no person did them yet (HT-560).

| Provider | Before: clicks, typed fields, pastes | Now: clicks, typed fields, pastes | What the clicks are now |
| --- | --- | --- | --- |
| Hetzner Cloud, DigitalOcean, Vultr | 4, 1, 1 | 2, 0, 1 | Open the page; Make server |
| OVHcloud | 4, 1, 3 | 2, 0, 1 | Open the page; Make server. Outside Europe also the region of the account |
| Amazon Web Services | 5, 1, 2 | 3, 0, 1 | Open the page; Copy command; Make server |
| Microsoft Azure | 5, 1, 4 | 3, 0, 1 | The same |
| Google Cloud | 6, 1, 0 | 3, 0, 1 | The same. Before, the key was a file to choose |
| Proxmox VE | 3, 2, 2 | 2, 0, 1 | Copy command; Make server |

A choice of the region counts as one click before. The command is pasted one more time in the shell of the provider. With an approval
page (OD-CVM5), DigitalOcean needs no paste: Connect, the approval at DigitalOcean, and Make server. Two to ten servers need
the number and one more click, "See the total", because the person confirms the names and the exact total (CVM-034, item 2).

### An approval page of the provider (CVM-036, checked 2026-12-31)

All facts are from the documents of the providers. Nobody signed in, registered an application or ran a command.

| Provider | Approval page | Who registers, and how long | Rights and token life | A hub at home |
| --- | --- | --- | --- | --- |
| DigitalOcean | [OAuth with PKCE and no secret](https://docs.digitalocean.com/reference/api/oauth/) | A program registers itself with one request. No review is in the documents | Exact scopes. The access token lives 1 hour; a refresh token works one time | Yes. The return address can be `localhost` on any port |
| Amazon Web Services | [`aws login --remote`](https://docs.aws.amazon.com/cli/latest/userguide/cli-configure-sign-in.html) gives a code to paste. An application of our own is [only for approved agents](https://docs.aws.amazon.com/signin/latest/userguide/oauth-sign-in-overview.html) | Nobody, but it needs the AWS program on the hub | All rights of the person, 12 hours | Yes, with that program |
| Microsoft Azure | [Device code](https://learn.microsoft.com/en-us/entra/identity-platform/v2-oauth2-device-code) | The operator registers one public application. A [verified publisher](https://learn.microsoft.com/en-us/entra/identity-platform/publisher-verification-overview) is free and advised | `user_impersonation`: all rights of the person. The refresh token lives 90 days | Yes, but Microsoft [advises companies to block it](https://learn.microsoft.com/en-us/entra/identity/conditional-access/policy-block-authentication-flows) |
| Google Cloud | OAuth for a program on the same computer. [The device code does not permit cloud scopes](https://developers.google.com/identity/protocols/oauth2/limited-input-device#allowedscopes) | The operator registers one application. [Review](https://support.google.com/cloud/answer/13463817) takes about 10 business days for a sensitive scope. Before it, 100 persons in total | `compute` covers each project of the person | Only when the browser is on the computer of the hub |
| Vultr | [OAuth](https://docs.vultr.com/platform/iam/oauth) | The operator, from an account with a payment. [Vultr reviews it](https://docs.vultr.com/platform/iam/oauth/oauth-applications/management/how-to-submit-an-oauth-application-for-review); the time is not in the documents | A policy of ours. 1 hour, refresh 30 days | No. The exchange sends a secret, so a server of ours must hold it |
| OVHcloud | [An approval page for a key](https://docs.ovhcloud.com/en/guides/manage-and-operate/api/api-right-delegation) | The operator registers one application | Rights for each path. The person chooses the time | No. The secret of the application signs each call |
| Hetzner Cloud | None in the [API reference](https://docs.hetzner.cloud/reference/cloud) | | A token for one project | Only a token |
| Proxmox VE | None. [Its OpenID](https://pve.proxmox.com/pve-docs/pveum.1.html) only signs persons in | | A token with chosen privileges | Only a token |

The proposed design (OD-CVM5):

1. One command or one page, then one paste, for all eight providers (CVM-036, items 1 and 2). It needs no application, no secret of
   ours and no server of ours, and it works for each hub.
2. Then "Sign in with DigitalOcean". The hub registers itself, makes the PKCE verifier and keeps it. In the desktop application the
   approval returns to `localhost` and the connection is complete. On a telephone or in a browser on a different computer, the
   approval opens a page of anima.ing that shows the code, and the person pastes the code. That page keeps nothing, needs no secret
   and never learns the address of the hub. The code is of no use without the verifier. The hub writes each new refresh token
   before it uses the access token, because the old one works one time only.
3. Not now: Azure (often blocked, and all rights of the person), Google Cloud (review), Vultr (a secret of ours on a server of ours for
   each hour of each hub), AWS (a second program on the hub).

Steps that only the operator can do for item 2: (a) approve the public page on anima.ing; (b) with a DigitalOcean account of the
operator, approve the first connection, because the documents do not say if a program can register an `https` return address.
For Azure later: a Microsoft partner account, one public multi-tenant application, and the verification of the publisher. For Google
later: one project, the brand, a privacy policy, a video and the review. For Vultr later: one application from a paid account, its
review, and a server that keeps its secret.

## Conflicts that need a ruling

- **ETH-007:** For a rented resource, the hub only reads. An action uses the CLI tool of the
  service, on the operator's computer or in a job. Anima.ing's own systems would have to
  create and destroy these machines (CVM-015), not the customer's hub. That is a new kind of
  rented resource: Anima.ing is the service, not AWS in the customer's own account.
- **CMP-003:** Compute work must stay on the private network. Anima must not join a public
  compute network, for example c0mpute. A private rented machine on the customer's own
  network should not count (CVM-018), but the wording should say so.
- **MET-012:** Enrolment codes expire after 15 minutes and work only once. A slow GPU start
  can miss that window (CVM-016).
- **ETH-007 and the own account (decided, R-614):** ETH-007 and OD-W1 bring the key of a
  rented resource through the hub (SCR-006, JOB-010, VLT-007). CVM-025 keeps no key, so it uses only
  the CLI tool's own context on the person's computer, and no job runs it. R-928 replaces this for the own
  account: the hub keeps the credentials and calls the API of the provider itself (CVM-030).

## Open decisions

| Number | Decision | Recommendation | State |
| --- | --- | --- | --- |
| OD-CVM1 | Does this proposal take the route of the person's own provider account (CVM-025 to CVM-027)? CVM-015 says that "Anima.ing's own control plane, not the customer's hub, creates, starts, stops and destroys rented machines"; in this route, the CLI tool of the provider does it on the person's computer or in a job. | Yes, with one provider first: Hetzner Cloud and its CLI tool `hcloud`, because CVM-002 names Hetzner first. The route follows ETH-007 as written and needs no control plane. CVM-015 stays for the routes in which Anima.ing rents the machine. | **Decided (R-614, operator, 2026-12-02: "d"):** yes, as changed. R-294 (OD-THR26) already put the own account first for agent machines; this sets the mechanism. Hetzner Cloud only, `hcloud` on the person's computer only, no job and no key kept; a check with fixed sentences and no output shown; the enrolment code through standard input, `--ssh-key`, a stock image; removal with the typed name, then the device deleted; a label on each machine and a limit on their number; the client says that nothing removes a machine while the computer is off; an agent request always asks. SF-196 stays open. The state said, 2026-11-28: Open. R-928 (2026-12-22) replaces this decision with CVM-030. |
| OD-CVM2 | How does a machine in the fixed mode of CVM-029 act (1) when a payment fails, (2) when the person changes its mode, and (3) in the warnings at 80% and 100% of the cap? | Proposed in a side chat: (1) a failed payment still stops it: it sleeps with the other paid use and keeps its disk until the delete on day 30 (OD-OFR9 of [hosted-offering.md](../plans/hosted-offering-plan.md)); (2) a change of mode takes effect at the start of the next billing month; (3) the warnings show fixed machines apart from the cap. | Decided (R-676, 2026-12-03): as recommended. The operator answered "A: all three". |
| OD-CVM3 | CVM-029 is in this Draft. Is it built now, before a machine that Anima.ing rents is approved (CVM-015)? (A) It waits, and is built with the rented machine. (B) A ruling approves CVM-029, and both modes are built now. (C) A ruling approves CVM-029, and only the metered mode is built now, with the one cap of the account; the fixed mode waits. (D) The whole proposal is approved now. | A: Anima.ing cannot rent a machine yet, and the route of CVM-025 to CVM-028 bills nothing. | Decided (R-676, 2026-12-03): C. The operator answered "C: metered only" (4:07 PM PT). |
| OD-CVM4 | Is the API text for several servers in one order (CVM-034) and for one paste to connect an account (CVM-036) accepted (CON-001)? The text is in `contracts/schema.graphql`. It only adds: no field that exists changes. | Yes. | Decided (R-1010, 2027-01-01): yes. |
| OD-CVM5 | Which provider gets a sign-in with its approval page? (A) DigitalOcean only, as the design in "An approval page of the provider" says. (B) None: one command and one paste for all. (C) DigitalOcean and Azure. | A, after the checks on real accounts: it is the only one with exact rights, no secret and no review. | Open. |
| OD-CVM6 | Is the new place of "New server" approved (CVM-035, item 3; PLN-019)? Part 1 of the mockup [own-cloud](../mockup/own-cloud/index.html) shows it: (A) a button "New server" beside "Add device" when an account is connected, two groups in the dialog "Add device", and both buttons on the empty screen. (B) Only the two groups in the dialog and the empty screen. (C) No change. | A: the button takes one step for a person who has an account, and a person who has none does not see it. | Decided (R-NEW-newserverbutton, 2027-01-01): A. |

## Needs

- A ruling on ETH-007, CMP-003 and MET-012 as they apply here. The business vault proposes an
  answer to each: the cloud creates and deletes rented machines and the hub only reads
  (ETH-007), a machine rented for one customer joins only that customer's network (CMP-003), and
  the cloud triggers the enrolment code after the machine has booted (MET-012, HCL-011, HCL-012,
  HCL-018). These answers are proposed, not ruled.
- Written consent from a GPU provider before any GPU add-on is offered.
- A published price list, after the suggested prices are ruled on.
- A finance model for the flat subscription (price, fair-use limits, how many heavy users it can
  carry), from Accounting.
- After approval: a work item in `docs/work-items/` (PLN-012) in the Use category, and a security review of
  enrolment, wipe and spending caps.
