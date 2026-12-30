---
kind: Proposal
state: Draft
evidence: Version 2 (2026-12-28) adds AIN-023 to AIN-025. Version 1 (2026-12-25) is the first form, written at the word of the operator in chat. AIN-001 to AIN-025 are not approved. Nothing is built from it. Its open decisions are OD-AIN1 to OD-AIN6.
---

# Proposal: layered instructions (write a rule one time, and each agent gets it)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 2. Date: 2026-12-28.
From: the operator, 2026-12-25, in the session that compared Anima.ing with Pi Roam. They asked for a plan for each of nine ideas; this is one.
Status: the header of this document holds the state (PLN-020). It is a proposal: build nothing from it (PLN-007).
Map: [work-plan.md](../work-plan.md), category Use. It serves row 4.24 of the [priority order](../plan/priorities.md).
Identifiers: AIN-001 to AIN-025, OD-AIN1 to OD-AIN6, tasks AN0 to AN6.
Language: STE (design specification Section 0).

## 1. The proposal in short

The person tells each agent the same things: "use British English", "never restart the database server in work hours". The rules are in
many files, for many programs, on many computers. A rule about a **device** has no place at all.

This proposal gives Anima.ing instructions at four levels: the hub, the device, the project, and the bot or thread. They add
up. Each agent of each vendor gets the ones that apply. Each line shows where it comes from, and a lower level can turn it off.

**An instruction is guidance. It is not a lock.** A model can ignore it. A lock is "Do not touch" (MCP-046), and the interface must
say the difference (AIN-016).

## 2. What exists

Read on `origin/dev` at `c200c40a37` (2026-12-25).

| Part | Today | Where |
| --- | --- | --- |
| Instructions of a bot | Built. The hub puts them before the text of the trigger | `crates/hub/src/fleet/bots/runs/compose.rs`; THR-263 |
| Instructions of a thread | None. The first prompt is all | |
| Files in a repository | `AGENTS.md`, `CLAUDE.md`. Each program reads its own by itself | |
| Flags for a start | Claude Code starts with a closed list of flags. `--settings` and `--setting-sources` are forbidden. No flag for a system prompt is in the list | `crates/agent-threads/src/drive/launch.rs`; the TH18 record |
| Settings files of the vendors | Anima.ing writes none | R-575, THR-213 |
| Note and "Do not touch" of a device | Approved | DEV-038, MCP-046 |

### 2.1 Overlap (PLN-004)

THR-213 (the policy of agents) is a **ceiling** that the hub enforces: the access level and the forbidden tools. This proposal is text only. It
gives no permission and takes none. [agent-memory.md](agent-memory.md) owns facts that agents write. Only a person writes an instruction. THR-263 keeps
the instructions of a bot; they become the lowest level here with no change of their text.

## 3. Requirements

### 3.1 The levels

- **AIN-001.** An instruction belongs to one level: the hub, a device or a group of devices, a project, or a bot or thread.
- **AIN-002.** The instructions add up in this order: hub, group, device, project, bot or thread. The agent gets the farthest first and the nearest last.
- **AIN-003.** A lower level can turn off one instruction of a higher level, for itself only. The higher one does not change.
- **AIN-004.** An instruction has a name, a text of at most 2,000 characters, and an on/off state. It can name the agent programs that get it. The default is all.
- **AIN-005.** The sum for one agent is at most 16 KiB. When it is more, the save is refused and shows the largest ones. The hub must never cut
  an instruction in silence.
- **AIN-006.** When two instructions disagree, both are given with their level, and the text says that the nearest one applies. The hub does not
  decide what a text means.

### 3.2 How an agent gets them

- **AIN-007.** The runner must put the instructions before the first prompt of a thread, in the same way for each program. It adds no flag and
  writes no file of a vendor (R-575).
- **AIN-008.** The instructions and the files of a repository both apply. The text says that the repository rules apply to the code of that
  repository, and that the instructions of Anima.ing apply to the machines and to the way of work.
- **AIN-009.** When an instruction changes, a thread that runs gets the change with its next prompt, as one short block. A turn in progress is not
  interrupted.
- **AIN-010.** After a compaction of the context, the runner must give the instructions again with the next prompt.
- **AIN-011.** An agent that works on a **different** device must get the instructions of that device too. The device reads of MCP return them,
  beside the note. `anima ssh` prints them one time for each thread and device, on standard error, when an agent runs it.
- **AIN-012.** A child thread and a worker of a bot get the instructions of their own place, and not a copy from the parent.
- **AIN-013.** When the runner cannot reach the hub, it uses the last instructions that it has, and the head of the thread says their age.

### 3.3 The person

- **AIN-014.** The page of a device, a project and a bot has **Instructions for agents**: first its own, then the ones from above, each with "From
  hub" or "From group Servers" and **Turn off here**.
- **AIN-015.** **What will an agent get?** shows the exact full text for a device, a project and a program. It lists the instruction files of the repository by name.
- **AIN-016.** When a text looks like a hard limit ("never", "must not", "do not"), the editor shows one line: "This is guidance. To block
  changes, turn on *Do not touch* for this device." The line is only a help, and it blocks nothing.
- **AIN-017.** The timeline shows the instructions that a thread got as one folded line. The text is not a prompt of the person and does not look like one.
- **AIN-018.** The save must refuse a text with a secret (RED-001), because the text goes to a vendor.

### 3.4 Who can write

- **AIN-019.** Only a person with a login or browser token can make, change or turn off an instruction. An API key, an MCP tool and a process of an agent cannot.
- **AIN-020.** An agent can propose an instruction as a card. The person reads the full text and saves it.
- **AIN-021.** Each change is in the audit log with the level and the name, and without the text. The earlier text is kept for undo ([undo-and-rehearsal.md](undo-and-rehearsal.md)).
- **AIN-022.** Each function has its `anima` command, then its read tool in MCP, then the client (CMD-030). The change has no MCP tool, by AIN-019.

### 3.5 A correction that comes again

- **AIN-023.** When the person gives an agent the same correction in two or more threads, the agent of the thread can propose an instruction (AIN-020). The card shows the text, the level, and links to the messages of the person that it comes from. The
  runner refuses a card when a link does not name a message of the person.
- **AIN-024.** A proposal that the person refused does not come again for the same level, also with different words when it names the same messages. The person can delete the list of refused proposals.
- **AIN-025.** The first version uses only the threads of one computer, which the agent there can read already. It adds no model call of the hub, and no message leaves the computer except the text that the person saves.

## 4. What the person sees

On the page of *db-1*, **Instructions for agents**:

> **Work hours** (this device) · "Restart nothing between 08:00 and 18:00, Berlin time."
> *This is guidance. To block changes, turn on Do not touch.*
>
> **Language** (from hub) · "Write in British English." · **Turn off here**

A Codex thread on a laptop runs `anima ssh db-1`. It reads the first instruction before the first output.

## 5. Security

- An instruction commands each agent on each machine. A person who can write one at the level of the hub controls all agents. AIN-019 and the
  audit entry of AIN-021 are the guards. A stolen login can do this. It can already start threads with full access (R-459).
- An agent must not raise its own text to an instruction. AIN-020 shows the full text, and not a summary.
- A new hub owner, or a hub that is not the hub of the person, must not send instructions to a computer. The runner takes them only from the hub
  that its switches permit (TH33).

## 6. Tasks

No task can start before a ruling names it.

| Task | Work | Needs | State |
| --- | --- | --- | --- |
| AN0 | A record: does each program (Claude Code, Codex, Grok) follow a text before the first prompt after 50 turns and after a compaction, compared with its own file | Nothing; use of the accounts of the operator | Not started |
| AN1 | The sum of the levels as a pure function, with its tests and its limits | Approval of Section 3.1 | Not started |
| AN2 | The contract text, the store and the `anima` commands | AN1, OD-AIN1 to OD-AIN3 | Not started |
| AN3 | The start of a thread, the change, and the compaction, on this computer | AN0, AN2 and its ruling | Not started |
| AN4 | The device reads and `anima ssh` | AN2 | Not started |
| AN5 | The mockup, then the pages and "What will an agent get?" | AN2 | Not started |
| AN6 | A correction that comes again (AIN-023 to AIN-025) | AN2, OD-AIN6 | Not started |

**The smallest useful version is AN1, AN2 and AN4:** a rule for a device that each agent reads when it touches that device.

## 7. How we know that it works

- AN0 decides the method. If a program follows the text in less than 9 of 10 cases after a compaction, AIN-010 must repeat it more often.
- A property test makes random levels and switches. The result must always have the order of AIN-002, and turn off only below the switch.
- A test proves for each path of an agent that no write is possible.
- A human check: the person finds where a rule comes from, and turns it off for one project, in less than 30 seconds.

## 8. Not in this proposal

- An import or a sync of `AGENTS.md` and `CLAUDE.md`. The files stay with the repository.
- Skills, prompt templates and personas.
- A lock that a lower level cannot turn off. It is useful only with more than one person (R-111).

## Open decisions

| ID | Question | Options and recommendation | State |
| --- | --- | --- | --- |
| OD-AIN1 | Which levels does the first version have? | (A) Hub, device, project, bot or thread. (B) Also groups. (C) Only hub and device. Recommendation: A, then groups | Open |
| OD-AIN2 | How are they given to the agent? | (A) As text before the first prompt, the same for all programs. (B) With a system prompt flag, where a program has one. Recommendation: A, unless AN0 shows that it is not followed | Open |
| OD-AIN3 | Can an agent with your login change an instruction from the command line? | (A) No, only the client and a person. (B) Yes, with an audit entry. Recommendation: A | Open |
| OD-AIN4 | Does `anima ssh` print the device instructions for you too? | (A) Only for an agent. (B) For each caller. Recommendation: A | Open |
| OD-AIN5 | Do agents that you start outside Anima.ing get the instructions? | (A) Only when they use the MCP server or `anima ssh`. (B) Anima.ing writes them in the global file of each program, after you agree. Recommendation: A. B is against R-575 | Open |
| OD-AIN6 | Can an agent propose a rule after you gave the same correction two times? | (A) Yes, as a card that you save or refuse. (B) No. Recommendation: A | Open |
