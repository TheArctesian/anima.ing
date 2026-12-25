---
kind: Proposal
state: Draft
evidence: Version 1 (2026-12-25) is the first form, written at the word of the operator in chat. LTL-001 to LTL-033 are not approved. Nothing is built from it. Its open decisions are OD-LTL1 to OD-LTL6.
---

# Proposal: live tools (an agent makes a small working tool, and the person and the agent use it together)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 1. Date: 2026-12-25.
From: the operator, 2026-12-25, in the session that compared Anima.ing with Pi Roam. They asked for a plan for each of nine ideas; this is one. They
also said that a person cannot change the interface or the functions of Anima.ing from inside.
Status: the header of this document holds the state (PLN-020). It is a proposal: build nothing from it (PLN-007).
Map: [work-plan.md](../work-plan.md), categories Use and See. It serves row 4.24 of the
[priority order](../plan/priorities.md) for the tool, because it continues TH151, and row 4.8 for the apps of Section 5.
Identifiers: LTL-001 to LTL-033, OD-LTL1 to OD-LTL6, tasks LT0 to LT8.
Language: STE (design specification Section 0).

## 1. The proposal in short

The person says: "Make me a checklist for the move of these four servers." The agent makes a small **tool**: a real page with
boxes, a table and a button. The person ticks a box on the phone. The agent sees it, and ticks the next one when its work is done.

A tool is not a picture in a reply. It **stays**, it keeps its state, and the person can pin it to a device or a project. A good tool can
become an app that is used again. This is the first way for a person to change Anima.ing from inside, with no code of their own.

## 2. What exists

Read on `origin/dev` at `c200c40a37` (2026-12-25).

| Part | Today | Where |
| --- | --- | --- |
| Charts, diagrams and images in a reply | Built. Anima.ing draws them itself. They have no state and run no code | `apps/client/src/lib/code/timeline/visual/` |
| Sandboxed visual and MCP Apps replies | Approved (R-457) as TH151, for one reply in the timeline. No code found | [agent-threads.md](agent-threads.md) Section 6.7 |
| Package views and commands | A draft: views with controls of Anima.ing, then a sandboxed frame with a message interface | [extensions-plan.md](../plans/extensions-plan.md) Section 3.4 |
| Code of a package in the hub | Forbidden | EXT-009 |
| The rules of the desktop window | The content policy permits only content of the application. A frame with the code of an agent does not run in it today | `apps/desktop/src-tauri/tauri.conf.json` |
| Pin, or a state that stays | None | |

### 2.1 Overlap (PLN-004)

TH151 owns the sandbox and the messages of a reply. **This proposal uses the same sandbox and makes no second one.** If LT1 starts first, it
does the sandbox part of TH151. Section 3.4 of the extensions plan owns packages, their grants and their actions. A tool here is made by the
agent of the person, for that person. It is not a package, until the person makes it one (Section 5).

## 3. Requirements

### 3.1 A tool

- **LTL-001.** A tool is one HTML document of at most 512 KiB, with its styles and scripts inside, a name, and one state.
- **LTL-002.** The state is one JSON object of at most 256 KiB on the hub. It is separate from the document, so a new version keeps it.
- **LTL-003.** Each change of the document makes a version. The hub keeps the last 20. The person can go back to one.
- **LTL-004.** A tool belongs to the thread that made it. The person can pin it to a device, a project or the first page of the phone. A pinned tool
  stays when the thread is archived.
- **LTL-005.** An agent makes, reads and changes a tool of its own thread. For a pinned tool, an agent of the same device or project can read the
  state and change it, and can propose a new version, which the person accepts.

### 3.2 The state

- **LTL-006.** The person and the agent change the state with small operations (set, delete, add to a list), each with the revision that it read. The hub does them in one order.
- **LTL-007.** When two changes touch different parts, both stay. When they touch the same value, the later one wins and the earlier writer gets the new state.
- **LTL-008.** Each open client gets a change in less than one second. A client that was offline reads the state again. It sends its own changes only if the
  values that it changed are the same as before. Otherwise it asks.
- **LTL-009.** The hub records who changed the state: the person, or the agent and its thread. The tool can show it.
- **LTL-010.** The state is data. An agent gets it in a fence, because a person can paste a text of others into it.

### 3.3 The sandbox

- **LTL-011.** A tool must run in a frame with an origin of its own, apart from the application. It has no access to the page of Anima.ing, its sign-in, its
  storage, the functions of the desktop application, or a different tool.
- **LTL-012.** A tool must have **no network**. It loads nothing from outside, sends nothing, and opens no window or download. A link opens in the browser of the
  person after a question that shows the full address.
- **LTL-013.** The only way out is a closed list of messages: read the state, change the state, read the data of LTL-018, propose a message (LTL-021), change its height, and
  report an error. The client checks the shape and the size of each.
- **LTL-014.** The camera, the microphone, the location and the clipboard are off. A copy button works through a message, after a press of the person.
- **LTL-015.** A tool that uses the processor for more than 5 seconds without an answer must stop, and shows "This tool stopped" with a button to start it. It must not
  make the application slow.
- **LTL-016.** If a platform cannot give this isolation, the tool does not run there. The client shows its name, its state as a table, and why.
- **LTL-017.** Around each tool, Anima.ing draws a frame with the name and "Made by an agent". A tool can never draw outside it. No tool may ask for a password: the
  frame says so when a field of the type password is present.

### 3.4 Live data

- **LTL-018.** A tool can show facts of Anima.ing, for example the state of four devices. It names them in a list of its own (a closed set of reads: device state, check state, one metric,
  container state). The person approves the list one time, for the named devices.
- **LTL-019.** The client reads the data with the sign-in of the person and gives only the approved fields to the tool.
- **LTL-020.** A tool never gets a secret, a note, a log, an address of the network or a text of a thread.

### 3.5 Messages and actions

- **LTL-021.** A button of a tool can **propose a message** to the agent. The text goes in the message field as a draft, and the person sends it. A web page must
  not command an agent (THR-065), and a tool is a web page.
- **LTL-022.** In the first version a tool cannot change anything in Anima.ing. Later it can ask for a named action, with the grants and the confirmation of Section 3.4.4 of the extensions plan.

### 3.6 Making a good one

- **LTL-023.** The agent gets a short guide and the design values of Anima.ing (colours, text, spaces, controls) as a style sheet that each tool can use. A tool follows the light and dark theme.
- **LTL-024.** The agent can read the errors that its tool had, and a picture of it, at the sizes of a phone and a desktop.
- **LTL-025.** A tool must work with the keyboard and at 200 % text size. The guide says so, and the check of LTL-024 names what fails.
- **LTL-026.** The answer has always a text form of the tool, for a client that cannot show it (as TH151 asks for a reply).
- **LTL-027.** Each function has its `anima` command (list, show, state, export, delete), then its MCP tool, then the client (CMD-030).

## 4. What the person sees

1. In the thread: the checklist, with four servers and six steps for each.
2. **Pin** has three places: this device, this project, first page of the phone.
3. On the phone, the person ticks "Backup made" for *web-1*. The agent sees it at its next step.
4. The person says "add a column for the DNS". The tool changes, and the ticks stay.

## 5. From a tool to an app

This answers the second part of the wish of the operator. Each step has value without the next one.

| Step | What the person can do | New risk |
| --- | --- | --- |
| 1. Tool | Use one tool with one state | The sandbox |
| 2. Form | **Make another**: the same tool with a new state. One tool "Server move" gives a list of moves | None |
| 3. Actions | A button does one approved named action | An action that the person did not want |
| 4. Private app | The tool gets a page and a palette command, and is exported as a private package of EXT-009 | A package from one hub on a different one |
| 5. Shared app | Other people install it | Code of other people. On hold (EXT-009) |

- **LTL-028.** Step 2: a form has a document and many states. A new version applies to all states only if the person agrees, and a state that does not fit stays with the old version.
- **LTL-029.** Step 3: the person grants each action for named devices. The confirmation is drawn by Anima.ing, never by the tool.
- **LTL-030.** Step 4: the package uses the manifest of Section 3.4.2 of the extensions plan. The export has no state and no grant.
- **LTL-031.** An app never runs code in the hub or the daemon (EXT-009). Work in the background is done by a bot (THR-261), which can change the state.
- **LTL-032.** A tool cannot change the built-in pages of Anima.ing. It adds a place of its own. An app that could change the sign-in page or an approval would make both worthless.
- **LTL-033.** One switch turns off all tools. The application must then work as before.

## 6. Security

- **A tool can lie.** It can draw a false "Approve" button. LTL-017 marks it, and an approval is never inside a tool.
- **A tool can leak.** With no network (LTL-012), the ways that stay are the link and the draft message. Each needs a press and shows its full content.
- The code of a tool comes from a model that may have read a bad web page. Treat it as hostile code.
- LT1 must prove the isolation on macOS, Linux, Windows, the web, iOS and Android. Each uses a different web engine.
- The change of the content policy of the desktop needs a separate security read, and the storage needs a change of K1 and K2 (CON-001).

## 7. Tasks

No task can start before a ruling names it.

| Task | Work | Needs | State |
| --- | --- | --- | --- |
| LT0 | A record: 15 tools that the operator wanted in the last weeks, and how many a table or a chart of Anima.ing already answers | The operator | Not started |
| LT1 | A spike of the sandbox on each platform, with a list of tries to get out | OD-LTL1 | Not started |
| LT2 | The contract text: the tool, the version, the state, the operations | LT1, OD-LTL2, OD-LTL3 | Not started |
| LT3 | The store, the state and the commands | LT2 and its ruling | Not started |
| LT4 | The frame in Code on the desktop, and the tools of the agent | LT3, a security read | Not started |
| LT5 | The mockup, then the pin and the phone | LT4 | Not started |
| LT6 | Live data (LTL-018 to LTL-020) | LT4 | Not started |
| LT7 | Step 2, the form | LT5, after 30 days of use | Not started |
| LT8 | Steps 3 and 4, as a change of Section 3.4 of the extensions plan | LT7 and a ruling | Not started |

**The smallest useful version is LT1 to LT4:** one checklist in one thread that keeps its ticks.

## 8. How we know that it works

- LT1 has at least 30 tries to leave the sandbox, on each platform. One that succeeds stops the work.
- A test makes 10,000 random changes from three clients and one agent. All must end with the same state, and no tick may be lost.
- A test makes a tool that never ends. The application must answer in 100 ms.
- A human check: a person who did not build it gets a useful tool from one sentence, on the phone, in less than 3 minutes.
- If fewer than 5 tools are open a second time after 30 days, do not build LT7 and LT8.

## 9. Not in this proposal

- A tool with a server part, a database of its own or a network connection.
- Themes and changes of the built-in pages. Themes are in the [site language plan](../plans/ui-site-language-plan.md).
- Use by more than one person (R-111).

## Open decisions

| ID | Question | Options and recommendation | State |
| --- | --- | --- | --- |
| OD-LTL1 | Can the code of an agent run in a sandbox inside Anima.ing? | (A) Yes, with no network, after LT1. (B) No: the agent only fills forms and tables that Anima.ing draws. Recommendation: A. B is safer and is the way back if LT1 fails, but it cannot make most of what you want | Open |
| OD-LTL2 | Where is a tool kept? | (A) On the hub, so the phone has it. (B) On the computer of the thread. Recommendation: A | Open |
| OD-LTL3 | Can a button send a message to the agent with no second press? | (A) No, it fills the message field. (B) Yes, for a tool that you mark as trusted. Recommendation: A, because a false tool could command an agent | Open |
| OD-LTL4 | Can a tool show live facts of your devices in the first version? | (A) After the checklist works (LT6). (B) From the start. Recommendation: A | Open |
| OD-LTL5 | Is this a part of Code, or an extension that you turn on? | (A) A part of Code, with one switch for all tools. (B) An extension. Recommendation: A for tools, B for the apps of step 4 | Open |
| OD-LTL6 | Does the sandbox part of TH151 move here? | (A) TH151 and LT1 are one task, done one time. (B) TH151 first, then this. Recommendation: A | Open |
