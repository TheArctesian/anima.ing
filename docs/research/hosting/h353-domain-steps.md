# H353: steps to a name for an application, and the providers of DNS

Date: 2026-12-31. Task H353 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md) (HOST-076).
This record informs OD-HOST-147. It adds no requirement. The operator, 2026-12-31, relayed by the session that
coordinates the Integrations work: "Big thing throughout this entire thing is minimsing friction".

A step is one action of a person: a press, a paste, a command or a choice that differs from the default. The counts
come from the code on `dev` at `6b0a5c9d8`, from the documents of Cloudflare and from the mockup
[routes/domains.html](../../mockup/routes/domains.html). They are not measured with people.

## 1. Today: a public web name on a hub that a person hosts

Once, on the server (5 steps): make a Cloudflare token that can change DNS, put it in a file, set the zone and its
identifier, set the public address of the hub, start the hub again.

For each name (9 steps): open Add a route, choose the application and port, type the full name, choose Public, add the
route, open the domain at the provider, make the record, select Check now, run the consent command on the machine.

Two facts make it worse:

- The screen gives no value for the `A` record (`dnsRecords` in `checks.ts`), so the person must know the address.
- **No route serves today.** Each route waits at `APPLICATION_RECORD`. Only tests set `application_recorded`; no code of
  the hub does. Task H112 owns that work, and it waits for OD-HOST-87. SF-331 gives the reason for the block.

The manual domain pages (Prepare, Confirm zone, Configure ingress, Confirm ingress, wildcard preview) are a separate
chain of 4 confirmations. No code of the routes reads their result, so no name needs them.

## 2. What happens to each step

| Step of today | Proposal |
| --- | --- |
| Token file, zone and zone identifier on the server | Goes when changes are on (H357): the connection writes the `DNS-01` record. With a connection that only reads, it stays. |
| Type the full name | Joined: choose the domain and accept or edit the suggested name. |
| Choose the application and port | Joined: suggested; already chosen when the person starts from an application. |
| Review of a redirect or a stream | Joined with the one confirmation. |
| Find the address of the hub | Goes: Anima shows the full record. |
| Make the record at the provider | Goes when changes are on. With a connection that only reads, one record by hand. |
| Check now | Goes: Anima checks again by itself. The button stays for a person who wants it. |
| Approve pending route, then Approve DNS check (requests of an agent) | Joined: one review with the exact change. |
| Prepare, Confirm zone, Configure ingress, Confirm ingress | Go from this path. They stay under Manual DNS, for a person who does not connect a provider. |
| Consent at the machine (public only) | Stays (Section 4). |
| Second factor on the account (a hub that a person hosts) | Stays, once for each account. |

## 3. The options, by steps

| Option | Connect, once | Private name | Public name | Certificate set-up on the server | A thief of the credential can |
| --- | --- | --- | --- | --- | --- |
| Closed (OD-HOST-147 C), with the new page | 0 | 4 | 6 | 5 | Nothing at the provider through this connection |
| Read only (A) | 7 | 4 | 6 | 5 | See the domains and records |
| A, then changes with a second token (H357) | 7, then 7 when first used | 2 | 4 | 1 | Change DNS of the zones of the second token |
| One token with changes from the start | 7 | 2 | 4 | 1 | Change DNS of each zone of the token, from the first day |
| With the verifier of OD-HOST-117 (A) | 7 and about 6 more, again at each new token (at most 90 days, OD-HOST-118 c) | As the option it guards | As the option it guards | As the option it guards | The same; the verifier only shows the limits |
| Cloudflare sign-in (OAuth) | about 3, and about 2 for changes | 2 | 4 | 1 | What the person approved at Cloudflare |

- The operator chose one token that reads and changes, for all domains, without the verifier (2026-12-31;
  R-NEW-dnswrite). One confirmation before each change stays.
- The 7 steps: Connect, open the link, Continue, Create, copy, paste, Show my domains. The link fills in the permissions.
- A private name with changes on: Add a name, then one confirmation that shows the exact record and who can open it.
- By hand, two more: open the domain at the provider, make the record. A public name adds two: choose Everyone, and
  the consent at the machine.
- Each option gives all domains with no set-up for each domain. "One zone for each token" (OD-HOST-147 B) repeats the 7
  steps for each domain.

Recommendation: A now. It gives the list of domains with the smallest risk, but it saves no step for a name. The
large saving comes with H357, which needs its own ruling. The sign-in of Cloudflare has the fewest steps, and Anima asks
for the exact rights, so the person cannot make a token that is too wide. It needs an application that Anima.ing
registers for the public (this cannot be undone), a verified domain and a relay for the address of each hub. Not
confirmed: that its rights let the hub list the zones. Put it to the operator after A works.

## 4. Consents that rulings require, and their cost

| Consent | Rule | Cost |
| --- | --- | --- |
| The administrator of the machine allows a public port | R-390 (OD-HOST-43), R-815 point 2 | One command on the machine for each public application port. It stops the one job until it is done. Private names need none. |
| The person approves the exact DNS change | R-815 point 3 | None extra: it is the one confirmation. |
| Changes to live DNS need separate authorization | R-815 point 3 | A ruling before H357, and one permission of the person when changes are first used. |
| A signed-in person reviews the request of an agent | R-815 point 1 | One review in place of two pages. |
| The token of the certificates is a file with one zone | R-798 | 5 steps on the server until a ruling lets the connection do it. |

## 5. Cloudflare facts (documents read on 2026-12-31; no request was sent)

- A check of a token gives its status and dates, never its rights
  ([verify](https://developers.cloudflare.com/api/user/tokens/methods/verify/)). The rights need a further permission
  ([token details](https://developers.cloudflare.com/api/user/tokens/methods/get/)). Anima must say "unknown", not "read only".
- The hub can refuse a Global API Key by its prefix `cfk_`
  ([token formats](https://developers.cloudflare.com/fundamentals/api/get-started/token-formats/)).
- A link can fill in the permissions and the name, not the end date
  ([template links](https://developers.cloudflare.com/fundamentals/api/how-to/account-owned-token-template/)).
- Sign-in for applications of others exists since 2026-06-03
  ([changelog](https://developers.cloudflare.com/changelog/post/2026-06-03-public-oauth-clients/),
  [client](https://developers.cloudflare.com/fundamentals/oauth/create-an-oauth-client/)).
- 1,200 requests in 5 minutes for each user, all applications together
  ([limits](https://developers.cloudflare.com/fundamentals/api/reference/limits/)).

## 6. The next providers (proposal for H356)

| Order | Provider | Why | Same key as its cloud servers? |
| --- | --- | --- | --- |
| 1 | Hetzner | Many people who host at home or on a small server use it; read tokens; safe add and remove | Yes, in one project. No key for DNS alone is documented: recommend a separate project ([source](https://docs.hetzner.com/networking/dns/migration-to-hetzner-console/features-and-differences/)) |
| 2 | Porkbun | The person approves exact rights in the browser; the key reports its rights ([source](https://porkbun.com/api/json/v3/spec)) | No cloud servers in Anima |
| 3 | DigitalOcean | Exact rights for domains ([source](https://docs.digitalocean.com/reference/api/scopes/)) | Yes, but recommend a key for domains alone |
| 4 | OVHcloud | Rules for each path; the key reports its rules ([source](https://eu.api.ovh.com/v1/auth.json)) | Yes if its rules allow; recommend a key for `/domain/zone` alone |
| Later | Vultr | The key itself has no limit to DNS ([source](https://docs.vultr.com/support/platform/api/can-i-scope-api-keys-to-specific-products)) | Yes; recommend against it, because it also controls servers |

One key for servers and DNS saves the connect steps, but one theft then reaches both. Offer it as a choice of the person
only where the key already has the right, and never ask for wider rights on the key of a cloud account.
