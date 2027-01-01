# The security review of the Routes page (H355)

Date: 2027-01-01. A separate reviewer read the branch `feat/routes-by-domain` against `feat/int-domains`: the page Routes with the domains,
the records and the approval of a DNS change, the query `dnsChanges`, its command and its tool. The hub behind the page has its own
review, [h354-security-review.md](h354-security-review.md). The reviewer ran the parts of the page with a made-up provider, ran no Rust
build and called no provider.
Task row: H355 of [hosted-applications-plan.md](../../plans/hosted-applications-plan.md) (HOST-076).

No finding was High. The reviewer found no way for an API key, a sign-in of the app or a sign-in of the command to approve without a
code, and no way to make the hub write a change other than the one that the page sent.

| Finding | Weight | Correction |
| --- | --- | --- |
| The review hides the TTL, and shows the proxy of one side only. A program could ask to publish an address that the provider hid, and both sides looked the same | Medium | Both sides show the TTL and what visitors see. A new value names the parts that it changes |
| A program with the sign-in of the command is shown as the person: "Your request", "A person" | Medium | "You, on this page" is only for a change that the page itself prepared. Each other one says a sign-in or a program, and "Approve it only if you asked for it." The command says the same |
| "No record for this name" can be false, because a new record can stand beside others | Low | "No record is replaced" |
| A late answer puts a different change in an open review | Low | A request opens its review only when the person opened and closed nothing since |
| A write that fails after the person closed the review gives no word | Low | A review belongs to one opening. A result that comes later shows on the page |
| After a lost answer the page offers the approval again, and its second refusal gives wrong advice | Low | The page asks the hub for the state of the change. It waits 120 seconds, because one list at the provider can take 45 |
| The page names fewer rights of the token than its link fills in | Low | It names them all, and says that Anima cannot see which rights a token has |
| The review does not say to which of two accounts, or of two domains with one name, a record goes | Low | It names the account and the owner. Nobody approves before the page has read them. The active domain takes a new record |
| After Disconnect the dialog stays open and empty | Low | It closes, and the page says that the provider is disconnected |
| The question of the command does not say which account gets the record (older than this branch) | Low | It names the domain with its state, its owner and its account, and who asked |

The hub also turns the characters that hide or turn a part of a line into spaces, in each text of the provider.

## The looks at the corrections

The same reviewer read the corrections four times, and ran those of the page with a made-up provider. The first look closed the two Medium findings.
It found that the lost result, the names of the rights and the equal domains were closed only in part, and it found the empty dialog.
The second look (`89ef077280`) closed these four, and found the question of the command. The third look (`f01771d75c`) checked that the
button of the approval neither stays off for ever nor comes back too early, and asked the command to name two equal domains of one
account as well. That is corrected in `efea968b23`. The fourth look
closed it: no finding of High, Medium or Low is open.

What stays, and why:

- A browser that is signed in to the hub approves without a code. That is the rule of H354. The review is the protection, so each part of
  the change is in it.
- A late answer can open a review over the form "Add a route". The person asked for that change, and the review shows it.
- A new request during the read of the records after "Add a route" stops the proposal of its record, with no word. The route shows that it
  has no record, and the button "Add the record" starts it again.
- When the domains of an account cannot be read, the page cannot know that two domains have one name. It says that it cannot read them.
- The page finds the way to the browser by the words of the hub. If the sentence changes, the link goes away and the check stays.
- A person cannot refuse a change. It ends after 30 minutes.
- `anima domain change show` prints the ID of the account and not its label, and `change list` has no account. The question of the
  approval names them.

Not tested: a real Cloudflare account, a record on live DNS, two real domains with one name, a password manager on the field of the token, and
the page in the installed app. HT-NEW-routespage and HT-557 have the steps of the operator.
