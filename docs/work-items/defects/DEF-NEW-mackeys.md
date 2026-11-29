# DEF-NEW-mackeys: on a Mac, the Option key most likely acts as Command, and paste does not paste

Progress: the index [README.md](../README.md) holds the state of this item (PLN-006). The plan register in [work-plan.md](../../work-plan.md) Section 9 lists the index.

| Item | Value |
| --- | --- |
| Identifier | DEF-NEW-mackeys |
| Kind | Defect |
| Owner | [design-spec.md](../../spec/design-spec.md): RA-030 (VNC to macOS Screen Sharing), RA-005 (the paste) and RA-006 (the keys) |
| Serves | Row 0 of the work plan (finish the device manager) |
| Version | 1.0 |
| Date | 2026-11-28 |
| Origin | The remote access sweep of 2026-11-28 (the note "Ideas from Remote Access" of the business vault, idea 2 and "Checked after the sweep"). Read from the code at `3ff9f95ba` and from sources outside Anima. Nobody ran it on a Mac. |

## Effect (likely; not tested)

In a VNC session to a Mac:

- The Option key most likely arrives as Command. Option+Q can quit the remote application, and Option characters (for example "é" from Option+E, then E) do not type.
- "Paste" sends Ctrl+V. A Mac does not read Ctrl+V as paste, so the text goes to the clipboard of the Mac and is not pasted.

## Cause (read from the code and from the sources; not measured)

- The VNC server of macOS (it announces `RFB 003.889`) reads the keysyms Meta_L and Meta_R (0xffe7, 0xffe8) as Option. It reads Alt_L and Alt_R (0xffe9, 0xffea), Super_L and Super_R (0xffeb, 0xffec) and Hyper as Command. Apple does not document this. The sources agree:
  - andrewtheguy/zdesk@99b5f18 `docs/apple-vnc-889.md:807-812` (MIT): measured on macOS 26.
  - burakgon/OpenScreens@0be57b6 `Packages/OpenScreensKit/Sources/OpenScreensCore/Input/RemoteKeys.swift:44-56` (MIT): it sends Super_L for Command and Meta_L for Option to an Apple server only, with tests in `Packages/OpenScreensKit/Tests/OpenScreensCoreTests/RemoteKeysTests.swift:172-183`.
  - The maintainer of TigerVNC on the list tigervnc-users (2025-11-02), the code of avnc, and issue 1716 of Remmina.
- In the browser, guacamole-common-js gives the Option key as Alt_L (0xffe9). The client sends the keysym that it gets (`apps/client/src/lib/sessions/view/guacamole/keys.ts`). The gateway passes a key to the device with the same number ([s2-vnc-tasks.md](../../plans/one-click/s2-vnc-tasks.md), T6). No part of `crates/anima-gateway/src` changes a key for a Mac.
- `pasteText` (`apps/client/src/lib/sessions/view/guacamole/input.ts:31`) sets the clipboard of the device and then sends Ctrl+V, for each device.
- The gateway already reads the banner of the server (`crates/anima-gateway/src/vnc/sign_in.rs:14`).

## Correction (proposed; not built)

- [ ] For a VNC device whose server announces `RFB 003.889`, the gateway sends Alt_L and Alt_R as Meta_L and Meta_R, so that Option arrives as Option.
- [ ] For the same device, the paste sends Super_L with V (Command+V) in place of Ctrl+V.
- [ ] Tests for both, from the key table above. A device with a different banner keeps the keys of today.
- [ ] A check by a person on a Mac: Option+E, then E, types "é"; Option+Q does not quit the remote application; "Paste" pastes. When the correction is built, add this check to [need-human-testing.md](../../need-human-testing.md) (PLN-014).

What this does not change: the client keeps the Command key on the operator's computer (`SYSTEM_MODIFIERS` in `keys.ts`; the tests "keyFilter (D-8)"). RA-065 of the design specification would send Command to a Mac; OD-71 holds that question.
