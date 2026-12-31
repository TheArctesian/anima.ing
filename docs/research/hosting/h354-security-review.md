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

## The third look (2027-01-01)

The last corrections of the table had been checked by tests only. A different reviewer read them, and only them and the code that they
touch: the new code, the turn of a write, the separate limits, what says that a write arrived, and the words of the provider. The
reviewer ran no build and called no provider. The turn of a write, the separate limits and the words of the provider did what the table
says. The new code did not stop guessing, and there were six small findings. Each one is corrected, with a test that fails without it or
that proves the rule.

| Finding | Weight | Correction |
| --- | --- | --- |
| One request with many guesses went on after the fifth wrong code had deleted the sign-in | High | A sign-in that is gone passes no code, right or wrong. The reveal of a sealed record used the same check and has the same correction |
| A program with the sign-in of the app could make new sign-ins of the command, each with a new count | High | The wrong codes count for the person, of all sign-ins. The fifth takes no code for an hour and writes a warning. A browser session still approves |
| A change that no approval can write cost the person a code | Low | The hub refuses it before it asks for the code |
| A read that began before the write ended could say that the write did not arrive | Low | The time of the question counts, not the time of the answer |
| Proposals at the same time could pass the limit of 50 | Low | They count one after the other |
| A program could use up the requests of the token at the provider | Low | 120 requests in a minute for all programs together; a person has no such limit |
| A copy of the note on a different record made that record one of Anima | Low | A new record must also have the kind and the name of the change, and be the only one |

The same reviewer then read these corrections. The two High findings are closed, and so are the others but the limit of the requests:
it counted the calls of the hub and not the requests to the provider, and `dnsChange` had none. It now counts each request, at the one
place where a request of a program leaves the hub. The reviewer read that correction too (commit `f27c550fc3`): closed, and nothing new.
Nothing of the review is open.

The reviewer names two things that stay:

- A program with the sign-in of the app can give wrong codes on purpose, so that no code approves for an hour, again and again. It stops
  approvals and permits none. A browser session still approves, a new second factor opens the codes again, and the warning says to sign
  out of the app and of the command.
- A right code of the person starts the count again, so a program can make at most four more guesses for each approval of the person.

No test has: the limits of 45 seconds and 32 MiB for one list, guesses in parallel requests or over a socket (guesses in one request and
with two sign-ins have one), and a request that ends during its write.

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
