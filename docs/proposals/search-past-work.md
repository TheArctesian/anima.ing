---
kind: Proposal
state: Draft
evidence: Version 1 (2026-12-25) is the first form, written at the word of the operator in chat. SPW-001 to SPW-023 are not approved. Nothing is built from it. Its open decisions are OD-SPW1 to OD-SPW5.
---

# Proposal: search past work (find what was said and done, and open the exact place)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 1. Date: 2026-12-25.
From: the operator, 2026-12-25, in the session that compared Anima.ing with Pi Roam. They asked for a plan for each of nine ideas; this is one.
Status: the header of this document holds the state (PLN-020). It is a proposal: build nothing from it (PLN-007).
Map: [work-plan.md](../work-plan.md), categories Remember and Use. It serves row 4.24 of the
[priority order](../plan/priorities.md), because it completes "Search of threads" of the parity table of [agent-threads.md](agent-threads.md).
Identifiers: SPW-001 to SPW-023, OD-SPW1 to OD-SPW5, tasks SP0 to SP6.
Language: STE (design specification Section 0).

## 1. The proposal in short

"When did we last change the proxy, and why?" The answer exists. It is in a thread of three weeks ago, or in the audit log. Nobody
can find it.

This proposal adds one search over **what was said** (prompts and replies) and **what was done** (commands and changes). A
result opens the exact message or the exact change. Later, an agent can ask the same question.

## 2. What exists

Read on `origin/dev` at `c200c40a37` (2026-12-25).

| Part | Today | Where |
| --- | --- | --- |
| Threads on the hub | Built. The hub keeps the entries of a device **only when its switch is on**. The default is off | `agent_threads.entries`; THR-012, OD-THR19 |
| Imported sessions | The hub keeps a reference only. The content is read from the node when it is up | THR-287, THR-288 |
| Search of threads | Partly built; the parity table names TH4 and TH49 | [agent-threads.md](agent-threads.md) Section 6.9, row 14 |
| Commands on machines | The audit log keeps the text of each command, redacted, at most 4 KiB | RA-091, LOG-007 |
| Changes in Anima.ing | The audit log, by kind and target | `events.audit_log` |
| A text index | None in the hub. PostgreSQL has one of its own | |
| Agents and entries | Forbidden: "No MCP tool may return the entries of a thread" | THR-029, THR-018 |

### 2.1 Overlap (PLN-004)

[agent-threads.md](agent-threads.md) owns the list of threads and the find in one open thread. This proposal owns the search over all threads and
changes together. [undo-and-rehearsal.md](undo-and-rehearsal.md) owns the list of changes; the search finds a row of it and opens it.
[agent-memory.md](agent-memory.md) owns facts and their own search; this search never makes a fact.

## 3. Requirements

### 3.1 What is searched

- **SPW-001.** The search must cover: the prompts of the person, the replies of the agent, the titles of the threads, the commands
  of the audit log, and the changes that Anima.ing made.
- **SPW-002.** The output of tools, the reasoning of a model and the content of files are not searched. They are long, they hold most of the
  secrets, and they hide the good results.
- **SPW-003.** The search covers the threads whose entries are on the hub, and the threads of the computer of the person. It must not turn on
  the switch of OD-THR19.
- **SPW-004.** The page must say what it did not search: "3 devices do not share their threads. 1 device is offline." An empty
  result without this line would be false.
- **SPW-005.** The person can ask one node that is up to search its own sessions. The node sends only the results. The hub does not
  keep them. This follows THR-288.

### 3.2 The index

- **SPW-006.** The hub must keep the index in PostgreSQL, in a table of its own, with the text after redaction (RED-001).
- **SPW-007.** The index uses words without a language rule, and parts of words for names such as `proxmox-02` and `nginx.conf`. It uses no
  model and sends nothing outside.
- **SPW-008.** The index is made when the entries arrive. A search must not read all entries. The target is 300 ms for
  1,000,000 messages on the small hosted hub. SP0 measures if this is possible.
- **SPW-009.** When a thread, a device or an entry is deleted, its text must leave the index in the same transaction. When a device turns its
  switch off, its text leaves the index as its entries leave the hub.
- **SPW-010.** The person can rebuild the index. The size of the index is on the page Data retention, and its rows follow the retention of the threads.

### 3.3 The results

- **SPW-011.** A result shows: the thread or the device, who (you, the agent, the hub), the day, and two lines of text with the words marked.
- **SPW-012.** A result opens the exact entry, with the entries before and after it. If the entry is on a node that is down, the row says so
  before the click.
- **SPW-013.** Results from one thread are one group. A group shows its best result and a count.
- **SPW-014.** The filters are: said or done, device, project, agent program, and time. They are also words in the search field, for example `device:nas`.
- **SPW-015.** The order is by the match and then the newest. The person can select only the newest.
- **SPW-016.** The search is in the command palette and in Code, with the same field and the same results. There is no third search page.
- **SPW-017.** The hub does not keep what the person searched for. No log holds it.

### 3.4 Agents

- **SPW-018.** Step 1: an agent can search **what was done**, and the titles of threads. It gets the day, the device, the kind of change and the
  title. It gets no message. This agrees with THR-018 and THR-029.
- **SPW-019.** Step 2 (OD-SPW1): an agent can search the messages and gets at most 10 results of 300 characters, redacted. It never gets a full thread.
  This changes THR-029, so it needs a ruling.
- **SPW-020.** In step 2, the results are in a fence as data (MCP-008). An old conversation can hold a text of a web page.
- **SPW-021.** In step 2, a thread or a project can be marked "Not for agents". Its text is then in no result for an agent.
- **SPW-022.** The timeline shows each search of an agent with its words, and which threads it saw.
- **SPW-023.** Each function has its `anima` command, then its MCP tool, then the client (CMD-030).

## 4. What the person sees

The person types **proxy** in the palette. Two groups show:

- **Done:** "Route *shop.example* changed · 4 December · by Codex" and "`nginx -s reload` on *web-1* · 4 December".
- **Said:** "Move the shop to the new certificate. 4 December: …the **proxy** kept the old certificate, so I…"

A click on the second opens the thread at that reply. The last line of the list says: "1 device does not share its threads."

## 5. Security

- The index is a second copy of private text. SPW-006 to SPW-010 keep it in the same database, with the same life as the first copy.
- The redaction does not find each secret. A secret in a prompt can be found by the person who typed it, and in step 2 by an agent. This is
  the reason for two steps.
- In step 2, text of a Claude thread can go to the vendor of a different program.
- A search query must not reach the database as a query language. A test must try this.

## 6. Tasks

No task can start before a ruling names it.

| Task | Work | Needs | State |
| --- | --- | --- | --- |
| SP0 | A spike: 1,000,000 made-up messages in PostgreSQL 17 on the smallest hosted machine. Measure the time, the size and the cost of a write | Nothing | Not started |
| SP1 | The contract text, the index and its delete rules | SP0, OD-SPW2 | Not started |
| SP2 | Search of what was done, in the hub, the command and the MCP tool (SPW-018) | SP1 and its ruling | Not started |
| SP3 | Search of what was said, for the person only | SP1 | Not started |
| SP4 | The mockup, then the palette and Code | SP2, SP3 | Not started |
| SP5 | The search on one node (SPW-005) | SP4 | Not started |
| SP6 | Step 2 for agents | SP3, OD-SPW1, a security read | Not started |

**The smallest useful version is SP2:** "what was changed on this device, and when", for the person and for each agent. It needs no conversation text.

## 7. How we know that it works

- Write 25 real questions with the operator before the build. The correct result must be in the first five for 20 of them.
- A test deletes a thread and searches for each of its words. Nothing may come back.
- A test counts the results for an agent and for the person. The agent must never get a text that SPW-018 does not permit.
- A test has one device with its switch off. The page must name it.

## 8. Not in this proposal

- A search by meaning, with a model (OD-SPW3).
- An answer that a model writes from the results. In step 2 an agent can do that in a thread.
- A search in the files of a repository. Code has that.

## Open decisions

| ID | Question | Options and recommendation | State |
| --- | --- | --- | --- |
| OD-SPW1 | Can agents read parts of old conversations? | (A) Not at first; they get changes and titles only. (B) Yes, short redacted parts, with "Not for agents" for a thread or a project. (C) Never. Recommendation: A, then B after you used the search for a month | Open |
| OD-SPW2 | Is the search in PostgreSQL? | (A) Yes. (B) A separate search program on the hub. Recommendation: A. A second program costs memory on a small hub | Open |
| OD-SPW3 | Do you want a search by meaning later? | (A) Only with a model on your own machines. (B) Also with a cloud model. (C) No. Recommendation: A, and only if the 25 questions fail with words | Open |
| OD-SPW4 | Is the output of tools searched? | (A) No. (B) Yes, for the person only. Recommendation: A | Open |
| OD-SPW5 | Does a device share its threads by default, so that the search finds them? | (A) No, OD-THR19 stays; the page shows which devices are left out. (B) Ask one time when the search is first opened. Recommendation: B, because it asks and changes nothing by itself | Open |
