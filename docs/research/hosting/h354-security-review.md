# The security review of the DNS accounts (H354, H357)

Date: 2026-12-31. A separate reviewer read the code of the branch `feat/int-domains`: the hub domain `domains::dns`, the caller and the
vault that it uses, `anima domain` and the tools `anima_dns_*`. The reviewer ran no build and called no provider.
A second look at the corrections found two that were not complete (the approval and the limit of the waiting changes) and a disconnect
that a new token could undo. The table says what the code does after both looks.
Task rows: H354 and H357 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md) (HOST-076).

| Finding | Weight | Correction |
| --- | --- | --- |
| A program with a shell can approve a change with the sign-in of the command | High | `approveDnsChange` asks for a new code of the second factor each time, and that code opens nothing else. A browser session needs none |
| A declared agent can connect, replace and disconnect an account | Medium | The three decisions use one check: a signed-in person, no API key, no declared agent |
| The question of the command hides the TTL and the proxy | Medium | It shows each part of both sides |
| A write that arrived is kept as failed when a person changed the record since | Low | The note of the record alone names the change |
| Disconnect does not wait for a write on its way | Low | It waits for the write for 15 seconds, then says to try again; a new token too |
| The lists of the provider have no total limit | Low | 45 seconds and 32 MiB for one list |
| An API key can fill the list of waiting changes | Low | Persons and programs have separate limits |
| The token is removed from the words of the provider after they are cut | Low | It is removed first |

What stays, and why:

- A person with no second factor can approve only in a browser. The page for it is task H355, so until then such a person cannot approve.
- Between the last look at a name and the write there is a short time in which a person can change the record at the provider. Cloudflare
  takes no condition with a write.
- Two hub processes on one database could each write a change of one name. One hub runs one process.
- The reviewer could not check the real answers of Cloudflare. The entry for the operator is in
  [need-human-testing.md](../../need-human-testing.md) (HT-NEW-dnsaccount).

Found sound: the refusal of API keys and of signed-out callers, one write for each approval, the check for changed records, the
records that Anima made, the seal of the token to its account, the fixed address of the provider with no redirect, and that no tool,
answer, log or audit entry holds the token.
