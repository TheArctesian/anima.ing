---
kind: Proposal
state: Draft
evidence: Version 1 (2026-12-25) is the first form, written at the word of the operator in chat. TMP-001 to TMP-024 are not approved. Nothing is built from it. Its open decisions are OD-TMP1 to OD-TMP5.
---

# Proposal: temporary permission (an agent with a small reach asks for more, for a short time)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 1. Date: 2026-12-25.
From: the operator, 2026-12-25, in the session that compared Anima.ing with Pi Roam. They asked for a plan for each of nine ideas; this is one.
Status: the header of this document holds the state (PLN-020). It is a proposal: build nothing from it (PLN-007).
Map: [work-plan.md](../work-plan.md), categories Foundation and Use. It serves row 4.24 of the
[priority order](../plan/priorities.md).
Identifiers: TMP-001 to TMP-024, OD-TMP1 to OD-TMP5, tasks TP0 to TP5.
Language: STE (design specification Section 0).

## 1. The proposal in short

An agent key can have a small reach: some devices and some operations (MCP-044). When the agent needs more, it stops, or
the person makes a larger key that stays for months.

This proposal adds a third way. The agent asks: **"Restart containers on the NAS, for 30 minutes, to replace the
disk."** The person approves on the phone. The hub removes the permission when the time ends.

**It is only for agents that have a small reach by choice.** The own threads of the operator keep their full reach. R-289
("maximum agent reach is a good thing"), THR-065 and R-936 do not change. No thread gets a new question.

## 2. Where it is real, and where it is not

A permission of the hub limits only an agent that has no other way in. This is the most important fact of this document.

| Agent | Does a permission of the hub limit it? |
| --- | --- |
| A run of a bot on the hub | **Yes.** Its container holds no token and no credential (K12) |
| An agent on a rented machine, or on the machine of a different person, with an agent key | **Yes**, for the devices of the operator |
| A program that connects from outside with an agent key | **Yes** |
| A thread on the own computer of the operator | **No.** It runs as the user, and can use the login of the user (THR-065). A question there would only look like protection |

The client must not offer this function for the last row (TMP-002).

## 3. What exists

Read on `origin/dev` at `c200c40a37` (2026-12-25).

| Part | Today | Where |
| --- | --- | --- |
| Keys with a scope and an expiry date | Built: read, write, builder, and a short list of permissions | `crates/hub/src/fleet/access/{tokens.rs,keys/permission.rs}`; INT-003 |
| A key with a list of operations and devices | Approved | MCP-044 (R-486) |
| "Do not touch" and the pause of agent changes | Approved | MCP-046, MCP-049 |
| "Ask" for one call of a tool | Built: the MCP server asks the person at that computer | MCP-002, MCP-013 |
| An approval on the phone | Built for the requests of a thread | MOB-073 |
| A permission with an end time | None | |

### 3.1 Overlap (PLN-004)

[cli-mcp-plan.md](../plans/cli-mcp-plan.md) owns the reach of a key (MCP-044). This proposal adds a **grant** on top of
that reach and changes no rule of it. MCP-013 asks for **one call** at one computer. A grant is for a **time**, and any
client of the person can approve it. Teams and roles are not here: R-111 defers sharing, and a later members plan owns them.

## 4. Requirements

### 4.1 The request

- **TMP-001.** An agent key can have the setting "Can ask for more". The default is off.
- **TMP-002.** The setting is not available for a thread that runs as the user on the computer of the person. The client says why.
- **TMP-003.** A request names: the operations (from the list of MCP-044), the devices, the time, and a reason of at most 300
  characters. The hub refuses a request that names all devices or all operations.
- **TMP-004.** The hub writes the words of the request from its own list. The reason is quoted and marked as the words of
  the agent (as THR-223).
- **TMP-005.** When a tool is refused because of the reach, the refusal must say which request would permit it. The tool is
  then not hidden without a word.
- **TMP-006.** A key can have one open request and at most 10 in 24 hours. After two refusals of the same request, it cannot
  ask again for 24 hours.
- **TMP-007.** A request that nobody answers ends after 60 minutes. The agent gets "not answered", which is not a yes.

### 4.2 The answer

- **TMP-008.** Only a person with a login or browser token answers. An API key, an MCP tool and a process of an agent cannot (THR-031).
- **TMP-009.** The person can make the request smaller before they approve: fewer devices, fewer operations or a shorter time.
  They cannot make it larger in the same step.
- **TMP-010.** The times are 15 minutes, 30 minutes, 1 hour, 4 hours, and "this task" (at most 24 hours). There is no
  "always". A person who wants that changes the key.
- **TMP-011.** These can never be in a grant: the read of a secret, a trust decision, a change of a key or a permission, the
  answer to a request, a payment, and a delete of the tier `name` (UI-033).
- **TMP-012.** A device with "Do not touch" cannot be in a grant.

### 4.3 The end

- **TMP-013.** The hub must check the end time in the same transaction as each use. A timer alone is not sufficient, because a
  timer can be late.
- **TMP-014.** At the end, the hub deletes the grant and closes each live stream and session that needed it. Work that
  already started on a device finishes or stops as that work defines. The person sees which.
- **TMP-015.** A person can take a grant back at any time. The same rules as at the end apply, at once.
- **TMP-016.** The pause of agent changes (MCP-049) stops the use of each grant. The time continues to run.
- **TMP-017.** After a restart of the hub, a grant with an old end time gives nothing.
- **TMP-018.** If the clock of the hub moves back, a grant must not get longer. The hub also keeps the time that it measured.

### 4.4 The record

- **TMP-019.** The audit log keeps each request, answer, change, use, end and take-back, with the key and the person.
- **TMP-020.** Each change that a grant permitted names the grant. The list of changes ([undo-and-rehearsal.md](undo-and-rehearsal.md)) can then
  show "3 changes with this permission".
- **TMP-021.** At the end, the person sees one line: what the agent used and what it did not use. If a grant was not used, the
  line says so.
- **TMP-022.** While a grant is active, the client shows it beside the hub status, with its time and **Take back**.
- **TMP-023.** The end of a permission does not undo what the agent did. The interface must not say "safe again".
- **TMP-024.** Each function has its `anima` command, then its MCP tool, then the client (CMD-030). An MCP tool can ask and read. It cannot answer.

## 5. What the person sees

On the phone: **"Triage bot asks: restart containers on NAS, for 30 minutes."** Below it, in quotation marks: "To replace the failed disk of
the media stack." The buttons are **Allow 30 minutes**, **Change** and **Refuse**.

At the end: **"Permission ended. Used 2 times: restarted *plex*, restarted *sonarr*. Both can be undone."**

## 6. Security

- An agent can ask many times until a tired person says yes. TMP-006 limits this, and the words come from the hub (TMP-004).
- An agent with a grant can make a lasting way in, for example a new container with a mounted disk. The end of the grant does not
  remove it. The list of operations must mark such operations, and the request then says "can make lasting access".
- A race between the end and a change is a real fault class. TMP-013 needs a test with many requests at the end time.
- The work changes K1 and K2, and needs a ruling (CON-001) and a separate security read.

## 7. Tasks

No task can start before a ruling names it.

| Task | Work | Needs | State |
| --- | --- | --- | --- |
| TP0 | A count: which agents of the operator have a small reach today, and how often was a call refused. If the answer is "none", stop here | MCP-044 and MCP-048 built | Not started |
| TP1 | The contract text of the request and the grant | TP0, OD-TMP1 to OD-TMP3 | Not started |
| TP2 | The hub: the grant, the check in the transaction, the end, the take-back | TP1 and its ruling, a security read | Not started |
| TP3 | `anima` commands and the MCP tools that ask | TP2 | Not started |
| TP4 | The mockup, then the request on the phone and the line of the active grant | TP2 | Not started |
| TP5 | The summary at the end, with the list of changes | TP4, UR5 | Not started |

## 8. How we know that it works

- A test sends 1,000 changes around the end time. None after the end may pass.
- A test proves each item of TMP-011 for each path: GraphQL, the command and MCP.
- A test restarts the hub and moves its clock. No grant gets longer.
- A human check: a person says in 10 seconds what they would allow, from the phone card alone.

## 9. Not in this proposal

- Roles, teams and permission of other people.
- A limit on the own threads of the operator.
- A password that is given for a short time. The hub never gives a secret to an agent (MCP-004).

## Open decisions

| ID | Question | Options and recommendation | State |
| --- | --- | --- | --- |
| OD-TMP1 | For which agents is this? | (A) Only agents with a small reach that you selected: bots, rented machines, outside programs. (B) All agents, also your own threads. Recommendation: A. B is against R-289 and would not be real protection | Open |
| OD-TMP2 | What is the longest time? | (A) 24 hours. (B) 4 hours. (C) 7 days. Recommendation: A | Open |
| OD-TMP3 | Can a grant permit a command in a shell? | (A) No, only named operations. (B) Yes, on one device. Recommendation: A. An API key cannot open a session today (INT-003), and a shell makes each other limit empty | Open |
| OD-TMP4 | Does an approval need Face ID or a fingerprint on the phone? | (A) Yes, for a change operation. (B) No. Recommendation: A, where the phone has it | Open |
| OD-TMP5 | When is it built? | (A) After the first version of [problem-agents-plan.md](../plans/problem-agents-plan.md) shows that agents need it. (B) Now. Recommendation: A. Until then nobody waits for it | Open |
