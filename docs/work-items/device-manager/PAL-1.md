# PAL-1: The command palette and its field "Search or jump to" in the navigation bar

Progress: the index [README.md](../README.md) holds the state of this item (PLN-006). The plan register in [work-plan.md](../../work-plan.md) Section 9 lists the index.

| Item | Value |
| --- | --- |
| Identifier | PAL-1 |
| Kind | Work item |
| Owner | [design-spec.md](../../spec/design-spec.md) Section 5.3 (NAV-011) |
| Serves | Work plan Section 4, tier 0 (finish the device manager) |
| Version | 1.2 |
| Date | 2026-12-02 |
| Origin | The operator, 2026-11-19 (R-224: "A: all, with the jump field"), and R-115, which took NAV-011 |

## Reason

The interface review of 2026-11-19 drew a field "Search or jump to" at the top of the navigation bar, and the operator approved it with the upgraded screens (R-224). The function behind the field is not new: NAV-011 already requires a command palette that opens with ⌘K or Ctrl+K (R-115). No part of NAV-011 is built. The Code section has its own palette (`apps/client/src/lib/code/palette/CommandPalette.svelte`) on ⌘K, and on Alt+Shift+K in a browser on Windows and Linux (R-398), with a key table (`apps/client/src/lib/code/palette/keys/KeyTable.svelte`). T4 makes one palette: on the Code page the commands of Code are one more source, and the key stays one key (corrected 2026-12-02, R-NEW-paletteextras; the text said that the client had no palette and no shortcut). This item builds NAV-011 and adds the field that R-224 approved.

## Decided

NAV-011 (R-115), with the key changed by R-NEW-paletteextras (OD-PAL5):

- The palette opens with ⌘K on macOS, with Ctrl+K in the desktop application on Linux and Windows, and in a browser with the key of the web key table (R-398): Alt+Shift+K on Windows and Linux. Only the modifier of the platform is bound. It is one palette with the palette of Code.
- It finds devices by name, host and IP address, the pages, and the sections of Settings.
- For a found device it offers "Connect" with each protocol that is set up, "Wake" and "Open".
- It works with the keyboard only. It is an ARIA combobox with a list box.
- In a session tab the shortcut goes to the remote device, not to the palette.

R-224:

- The navigation bar has a field "Search or jump to" above the page items. The field shows the shortcut.

## Open decisions

The ruling R-224 approves the field. It does not give the words of these four points. Each has a recommendation; none is built until the operator answers.

| Decision | Question | Recommendation |
| --- | --- | --- |
| OD-PAL1 | What does the field do? | It is a button that opens the palette of NAV-011. It is not a second search: one place searches. |
| OD-PAL2 | What does the palette show when nothing is found? | One line, "Nothing found for "<text>"", and no other row. The text that was typed stays. Escape closes the palette. |
| OD-PAL3 | What does the palette show before a letter is typed? | The pages, then the devices that need a look, at most 8 rows. |
| OD-PAL4 | What is there on a phone, and in the bar that is collapsed to icons? | On a phone: no field and no shortcut; the Devices page keeps its own search. In the collapsed bar: one icon button with the same accessible name. |
| OD-PAL5 | Does the palette also offer the other actions of a device, the recent connections, the sections of Settings by key words, and a sheet of the shortcuts on `?`? (all-in-one sweep, 2026-11-28) | **Decided (R-NEW-paletteextras, operator, 2026-12-02: "d"):** yes, as changed, in task T6 after T4; the four parts are in the section "Decided by R-NEW-paletteextras". The row said, 2026-11-28: Yes, after T4. The sheet of shortcuts is from RemotePower (`?`; MIT). |

OD-PAL5 is decided; OD-PAL1 to OD-PAL4 wait for the operator. If the operator accepts the four recommendations, the design specification gets this requirement, with the number of that ruling:

> **NAV-015.** The navigation bar must show a control "Search or jump to" above the page items, with the shortcut of NAV-011 beside its words. The control opens the command palette of NAV-011 and does not search by itself. In the bar that is collapsed to icons the control is one icon button with the same accessible name. The phone layout has no such control. Before a letter is typed, the palette shows the pages and then the devices that need a look, at most 8 rows. When nothing is found, the palette shows one line that says so with the typed text, and keeps the text.

## Decided by R-NEW-paletteextras (OD-PAL5, 2026-12-02)

Task T6 builds these after T4. T1 still comes first.

- The actions of a found device add Edit, maintenance on and off, and copy the address. Delete opens the dialog of the typed name of UI-033 (DEV-014).
- Recent connections: the last 5 ended sessions, from `sessions(live: false)` of K1 (`contracts/schema.graphql:4468`). A session of a device that was deleted is left out. A row opens a new connection with the same protocol.
- Settings by key words: a list of key words beside each entry of `SECTIONS` (`apps/client/src/routes/settings/index.ts:20-29`). The palette finds a section by its title or by a key word.
- The sheet of the keys: `?` with no Ctrl, ⌘ or Alt opens a sheet of the keys of the client, made from the same key table as the bindings (`apps/client/src/lib/code/palette/keys/table.ts`). It does nothing when the focus or the target is editable (input, textarea, select, contenteditable, role textbox), in a terminal, or in the pane of a remote desktop session. There is no sheet on a phone. Source: rcourtman/Pulse@e6d4b3a `frontend-modern/src/hooks/useKeyboardShortcuts.ts:36-43,115-125` with its tests (`hooks/__tests__/useKeyboardShortcuts.test.ts:71,103,139`) (MIT, port with the notice); tyxak/remotepower@f08333b `server/html/static/js/app.js:33175-33190,33271-33300` (MIT, idea: it binds Ctrl and ⌘ on both platforms and skips fewer fields).
- The hub needs no change. Recent connections read `sessions` of K1, which the MCP tool `anima_sessions_list` already gives (CMD-030).

## Sources (version 1.1, all-in-one sweep of 2026-11-28)

From the all-in-one sweep of 2026-11-28 (the note "Ideas from All-in-One" of the business vault; checked against `origin/dev` at `9491da4dd`). Eight of its twenty tools have a palette. Fleet has a tested one whose rules fit T3 and T4: pages of a picker with a device search, a best match in tiers, Backspace and Escape go back one page, and only the modifier key of the platform. Source: fleetdm/fleet@99425786d `frontend/components/CommandPalette/CommandPalette.tsx:304-397` and `helpers.ts:22-127`, with tests (MIT; React, so port the rules, not the code). Fleet searches the devices on its server; with the 200 devices of DEV-001 the search of the client is enough.

## Tasks

| Task | Content | State | Commits |
| --- | --- | --- | --- |
| T1 | The operator answers OD-PAL1 to OD-PAL4; NAV-015 goes into the design specification with its ruling | Not started. Waits for the operator | |
| T2 | The mockup: the palette open, with results, with no result and before a letter, in the dark and the light appearance, in `docs/mockup` with its row (PLN-019) | Not started | |
| T3 | The pure search: devices by name, host and IP address, the pages, the sections of Settings; the order of the results; tests | Not started | |
| T4 | The palette: the combobox and its list box, the shortcut, the actions of a device (Connect, Wake, Open), no shortcut in a session tab; tests for the keyboard | Not started | |
| T5 | The field in the navigation bar and its icon form; the comparison with the mockup; the entry in `docs/need-human-testing.md` | Not started | |
| T6 | The parts of R-NEW-paletteextras: the other actions of a device, the recent connections, the Settings by key words and the sheet of the keys on `?`, with the tests of the guard of `?` | Not started. After T4 | |

The hub needs no change: the palette searches the devices that the client already has. A command of the `anima` program and an MCP tool do not apply: the palette is a control of the graphical client, and `anima devices list` already finds a device by name (CMD-030).
