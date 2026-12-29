# The record of the mockup provider-terms-warnings/index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [provider-terms-warnings/index.html](../provider-terms-warnings/index.html)
- Owner: [agent-threads.md](../../proposals/agent-threads.md) Section 4.19 (THR-225 to THR-237; tasks TH155, TH157, TH158, TH160, TH161); only THR-233 to THR-235 are approved. The confirmation also belongs to [bots.md](../../proposals/bots.md) BOT-038 and BOT-024.
- Screens: Frame 3 is built: the [terms dialog](../../../apps/client/src/lib/code/terms). The other frames are not built: the Usage account cards and the thread meters exist without the caution symbol (`AccountList.svelte`, `Meters.svelte`), the `sendAccounts` flag exists in the daemon and has no settings row, and reset credits and the in-app Codex sign-in do not exist.
- State: Proposed. The operator chose to build the confirmation of frame 3 on 2026-12-27 (R-975)
- Compared: `f8013acf8ffb0fdb47e86213c000ea30808e5a62` (2026-12-27, TH157), frame 3 only, in WebKit in dark at 390 and 1280 px with made-up data, for Codex on a device: the lead, the receiver of the messages, the two confirmations, the note, the link and the two buttons are as drawn, and nothing overflows.
- Differences: None known. The mockup is drawn before the new controls. Frame 3 follows OD-THR116: the same dialog opens from the first start and from the card Agents of the device. Frame 5 is the not-built reset-credits and in-app sign-in surfaces.

- Compared: `1c40b01ecf76a7bd41b53a1d9380b08f97ebded3` (2026-12-28, DS-14). Compared frame 3 with WebKit at 320 and 360 px. The solid dialog separates provider terms from the thread. At doubled text the copy scrolls above Not now and Confirm. The device card reports a failed withdrawal next to the affected control.
