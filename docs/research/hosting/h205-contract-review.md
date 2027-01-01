# Record: the independent review of the contract text of task H205

| Item | Value |
| --- | --- |
| Document | The review that CON-001 asks for: the findings on [h205-application-channel.md](../../../contracts/proposed/h205-application-channel.md) and [h205-k1.graphql](../../../contracts/proposed/h205-k1.graphql), and the answer to each. It adds no requirement (PLN-010). |
| Version | 2 |
| Date | 2027-01-01 |
| Reviewer | A separate agent that did not write the text and had no part in its design. It read the files, changed nothing and ran nothing. |
| Language | ASD-STE100 Simplified Technical English (STE) |

## 1. The first read (version 1 of the text)

Verdict: ready after the corrections F1 to F13. "The path itself is sound: I found no way for a local program or a different container
to receive a byte in place of the verified container, other than the holders of Docker rights that the text names."

| No. | Severity | Finding | Answer in version 2 |
| --- | --- | --- | --- |
| F1 | High | The application saw each stream from `127.0.0.1`. Some applications, for example PostgreSQL in its official image, ask for no password from there. A private route had no rule for it | The forwarder connects from the own address of the container, and never from a loopback source. A test in a throwaway container shows what the application sees (Section 4 of [the record](h205-contract-text.md)). The ports of databases stay as R-391 says |
| F2 | Medium | A UDP stream did not wait for the identity | It waits, always |
| F3 | Medium | Each user could read a hash of the final form, which holds passwords | `deployment` is random bytes, and the record has mode `0640` |
| F4 | Medium | The program could start the channel again during the step that withdrew it | The hold |
| F5 | Medium | Two inspections do not exclude a process number that the system used again | The control group of the process must name the container |
| F6 | Medium | The text claimed more than the proof gives: a program of the user of the link can take the place of the link | The limits say it, and say that the folder is the main protection |
| F7 | Medium | The forwarder removed its rights in an order that cannot work, and its filter did not name signals and Unix sockets | The order and the list are corrected |
| F8 | Medium | The claim could become larger than its limit of 8 KiB, and then all work of the machine stops | Only the entries of the setting are in the claim; the limit is 24 KiB, and the hub gets it first |
| F9 | Medium | One late proof ended each good stream of the application | It stops only new streams for 30 seconds |
| F10 | Medium | The reasons of the claim and of K1 did not agree | One list, and `FORWARDER_FAILED` in K1 |
| F11 | Medium | With an older link, the page said that the name serves | `timeout`, `refused` and `bad_request` also give `PROOF_FAILED` |
| F12 | Medium | No part could find a silent loss in 5 seconds | 5 seconds after the link finds it, and a limit for a silent loss (see F26) |
| F13 | Medium | A change of the setting stopped all container work until a new start of the program | The program reads the member again, as "Public ports" |
| F14 to F24 | Low | The source of the hub identity; two rules with one port; the user of the forwarder; the time of a withdrawal; rules checked only once; the version of the kernel; the audit entries; K3; K1 and older clients; R-390 and R-796; the limits of the wire | Each is corrected in the text |
| N1 to N3 | Note | A second port has no channel; the operator queue was old; the limit of 16 streams for each device | In the record; written again; in Part 4 |

On a container that starts as root (OD-HOST-148), the reviewer read each capability that K10 leaves and found that none lets the process
join a different network namespace: "Root is safe for the proof." Some facts about the kernel are from the memory of the reviewer and
not from a test. Task H208 tests them.

On the order of the build: right, with two additions. The clients get the new value of K1 before a hub sends it, and the hub gets the
larger limit of a claim before a daemon sends the member.

## 2. The second read (version 2 of the text)

Verdict: ready after the corrections F25 and F26. "No High finding is open." The reviewer found each of the first 27 points closed, apart
from parts of F7, F12 and F23, which F25 to F27 name. Version 3 has an answer to each new finding. The reviewer did not read version 3.

| No. | Severity | Finding | Answer in version 3 |
| --- | --- | --- | --- |
| F25 | Medium | The list of system calls was too short for the steps of the text, and a filter cannot check the address of a connection | The list is complete for the steps, and the limits say what the filter cannot do |
| F26 | Medium | The text used a confirmation of `here` that does not exist | The hub link answers each `here`. A silent loss ends the streams in at most 65 seconds |
| F27 | Low | The test address changes item 3 of R-802, and OD-HOST-149 did not name R-390 | Part 5 says it as a change that the operator accepts with the text. The row names R-390 |
| F28 | Low | A container whose address changed kept a channel that cannot connect | The program compares the address at each look. The reason `no_address` |
| F29 | Low | The rule for UDP removes an accepted function (HOST-050, OD-HOST-48) | The text says it, and the reason is `NO_PROOF_FOR_UDP` |
| F30 | Low | Details of the reasons | Corrected |
| F31 | Low | An application from before this text has no `deployment`; two sections were not in Part 1 | Corrected |
| F32 | Low | The daemon cannot know the limit of an older hub | It leaves the member out for one hour after a refusal |
| F33 | Low | A slow engine could end each good stream | A limit of 15 seconds |
| F34 | Low | An ordinary start of an application could show a failed proof for 30 seconds | The time ends early |
