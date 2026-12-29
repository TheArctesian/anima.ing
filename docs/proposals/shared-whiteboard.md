---
kind: Proposal
state: Draft
evidence: Version 1 (2026-12-25) is the first form, written at the word of the operator in chat. BRD-001 to BRD-024 are not approved. Nothing is built from it. Its open decisions are OD-BRD1 to OD-BRD4.
---

# Proposal: a shared whiteboard (the person and the agent draw on one board)

Progress: the plan register in [work-plan.md](../work-plan.md) Section 9 holds the state of this proposal (PLN-005).

Version: 1. Date: 2026-12-25.
From: the operator, 2026-12-25, in the session that compared Anima.ing with Pi Roam. They asked for a plan for each of nine ideas; this is one.
Status: the header of this document holds the state (PLN-020). It is a proposal: build nothing from it (PLN-007).
Map: [work-plan.md](../work-plan.md), categories Use and See. It serves row 4.24 of the [priority order](../plan/priorities.md).
Identifiers: BRD-001 to BRD-024, OD-BRD1 to OD-BRD4, tasks BR0 to BR5.
Language: STE (design specification Section 0).

## 1. The proposal in short

Some things are hard to write and easy to draw: a network, a layout, "move this there". The person draws on a board and circles a part. The
agent sees the board as a picture **and** as a list of items, and it draws on the same board.

What makes it different in Anima.ing: a box can **be** a real device. The agent can draw the network of the person from the records of the hub, and
the box *nas* shows if the NAS is up.

This is the least urgent of the nine proposals. Section 7 has a cheap test first.

## 2. What exists

Read on `origin/dev` at `c200c40a37` (2026-12-25).

| Part | Today | Where |
| --- | --- | --- |
| Diagrams of an agent | Built: a text form that Anima.ing draws. The person cannot move or mark a part | `apps/client/src/lib/code/timeline/visual/diagram/` |
| A selection on an image or a diagram | There is code for a crop and a selection in the reply inspector | `apps/client/src/lib/code/timeline/visual/{crop,selection.ts}` |
| Images to an agent | Built as attachments of the message field | `apps/client/src/lib/code/composer/attachments` |
| Maps of devices | Built, with places that the person sets | The Devices and Map pages |
| A board | None | |

### 2.1 Overlap (PLN-004)

The map of devices owns **where devices are**. A board is a drawing with no authority: to move a box on it changes nothing in Anima.ing.
[live-tools.md](live-tools.md) owns tools that run code of an agent. **A board runs no code of an agent.** It is drawn by Anima.ing from a list of items, so it does
not need that sandbox, and it can be built before or after it. It uses the same rules for the state (LTL-006 to LTL-009).

## 3. Requirements

### 3.1 The board

- **BRD-001.** A board has a name and at most 2,000 items. An item is one of: a pen line, a box, an ellipse, a line with or without arrow heads, a text, an image, and a
  device.
- **BRD-002.** Each item has an identifier, a place, a size, an angle, one of eight colours of the design tokens, and its author. Colour alone never carries a meaning (UI-003).
- **BRD-003.** A line can be fixed to two items. When a box moves, the line follows.
- **BRD-004.** A board belongs to a thread or a project. The person can open it in the right panel of Code, or in the full window.
- **BRD-005.** The boards are on the hub. Each change goes to each open client in less than one second.
- **BRD-006.** The person can export a board as PNG, SVG and JSON. An SVG file has no script.

### 3.2 The person draws

- **BRD-007.** The tools are: select, pen, box, ellipse, line, text, image, device, and erase. Undo and redo act on the changes of that person only.
- **BRD-008.** The board works with a mouse, a finger and a pencil. One finger draws with the pen and moves the board with the select tool. Two fingers always move and zoom.
- **BRD-009.** Each function works with the keyboard. A list of the items with their names and connections is there for a screen reader.
- **BRD-010.** The person selects a part and selects **Ask about this**. The message field gets the board, the selected items and a small picture as an attachment. The person writes and sends.

### 3.3 The agent draws

- **BRD-011.** The agent can make a board, read it, and add, change and erase items, at most 500 in one call.
- **BRD-012.** The agent reads the items as a list, and the board or a part of it as a picture with a grid of coordinates.
- **BRD-013.** The agent can give boxes and connections with no coordinates. Anima.ing then places them so that nothing overlaps. Models are not good at exact coordinates.
- **BRD-014.** The items of an agent have a mark. The person can hide them, keep them or remove all of one turn with one press.
- **BRD-015.** An agent must not change or erase an item of the person, unless the person selected it in the message. It draws beside it.
- **BRD-016.** Text on a board is data for an agent (MCP-008). Only the message of the person is an instruction.
- **BRD-017.** The view of the person never moves by itself when the agent draws. A small button says "Agent drew here".

### 3.4 Real devices

- **BRD-018.** A device item is a link to a device. It shows the name and the state now, and opens the device.
- **BRD-019.** **Start from my devices** makes a board from the records of the hub: the devices, their sites, and the connections that the hub knows. A connection that the hub does not know is not
  drawn. An agent can add it as its own item, which is then marked as a guess.
- **BRD-020.** When a device is deleted, its item stays as a grey box with its last name.
- **BRD-021.** An export of a board with devices asks first, because it can show the names of a private network.

### 3.5 Limits

- **BRD-022.** With 2,000 items, a move of the board must stay at 60 frames each second on the oldest supported phone. BR1 measures it.
- **BRD-023.** The hub keeps the last 100 changes of a board, so that one state can come back. A deleted board can come back for 30 days (UND-022).
- **BRD-024.** Each function has its `anima` command, then its MCP tool, then the client (CMD-030). The command shows a board as a list and exports it.

## 4. What the person sees

1. "Draw my network." The board has two sites, nine devices and their connections.
2. The person draws a circle around three boxes, and types: "Put these on a separate network. What breaks?"
3. The agent draws a dotted box around them and two red lines, each with a text: "The TV can no longer reach Plex."
4. The person removes the drawing of that turn, or keeps it and says "do it".

## 5. Security

- A board holds a map of a private network. It is private to the hub, and is never in a log, a push or a public link.
- An image can hold a text that commands a model. BRD-016 covers it, but the picture goes to the model as it is.
- An imported SVG is not accepted as an image, because it can hold a script.
- The store changes K1 and K2 (CON-001).

## 6. Tasks

No task can start before a ruling names it.

| Task | Work | Needs | State |
| --- | --- | --- | --- |
| BR0 | **The cheap test.** A pen and "Ask about this" on the diagrams and images that exist today. No board, no store | Approval of BRD-010 | Not started |
| BR1 | A record: an own drawing code or an open library (licence, size, touch, 2,000 items on a phone) | BR0 is used | Not started |
| BR2 | The contract text and the store, with the state rules of LTL-006 | BR1 | Not started |
| BR3 | The mockup, then the board on the desktop for the person | BR2 | Not started |
| BR4 | The agent draws; the automatic places | BR3 | Not started |
| BR5 | Real devices; the phone and the pencil | BR4 | Not started |

**The smallest useful version is BR0.** It answers the most common need ("this part here") with little work.

## 7. How we know that it works

- After BR0: if the operator marked fewer than 10 pictures in four weeks, stop. Then a full board has no user.
- A test: 10 sketches and 10 questions about them. The agent must point to the correct item in 8.
- A test changes a board from two clients and one agent at the same time. All must end the same.
- A human check with a finger on a phone and a pencil on an iPad.

## 8. Not in this proposal

- A full design tool, slides, or a mind map.
- A change of the real network by a move on the board.
- Other people on the board, and their cursors (R-111).

## Open decisions

| ID | Question | Options and recommendation | State |
| --- | --- | --- | --- |
| OD-BRD1 | Do we start with a full board? | (A) No, with marks on the pictures and diagrams that exist (BR0). (B) Yes. Recommendation: A | Open |
| OD-BRD2 | Do we write the drawing code or use a library? | (A) Decide after BR1. (B) Own code. (C) A library. Recommendation: A. The licence must permit a public repository and a paid product | Open |
| OD-BRD3 | Can an agent change what you drew? | (A) Only what you selected. (B) Yes, with undo. Recommendation: A | Open |
| OD-BRD4 | Is the board a live tool ([live-tools.md](live-tools.md)) and not a function of its own? | (A) No: Anima.ing draws it, with no code of an agent. (B) Yes, one tool that Anima.ing supplies. Recommendation: A, because it can then use real devices safely | Open |
