# The record of the mockup agent-device-leasing/index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [agent-device-leasing/index.html](../agent-device-leasing/index.html)
- Owner: [agent-threads.md](../../proposals/agent-threads.md) Section 4.16 (THR-165 to THR-189; tasks TH141, TH144, TH149); direction decided (R-439), not approved as a whole
- Screens: The [Test devices pane](../../../apps/client/src/lib/code/panel/device/DevicePane.svelte) in Code (TH144).
- State: Proposed
- Compared: `77d571751928587fba1e5ba5e7dc365006d93b70` (2026-12-05). Compared the [read-only simulator screen](../agent-threads/index.html#device-workspace) in the built Code route at 1440 and 720 px. Chromium decoded a generated AVC picture on a synthetic enrolled screen stream, refused a frame for the wrong generation, recovered on retry and closed the connection on Hide screen. Keyboard operation preserved the unsent parent draft. Prior comparison: `0388ce1bf5a43e99ba3720e58cebe737f3762eac` (2026-12-05). Compared the [implemented simulator lease pane](../agent-threads/index.html#device-workspace) with the built Code route at 1440 and 720 px. The pane sits beside the conversation at 1440 px and below its composer at 720 px. The keyboard check uses reported simulator selectors, retries a lost response with the same request ID, and reopens the pane before renewing and releasing the exact generation. The browser used a synthetic hub and desktop shell, and the unsent draft stayed in place.
- Differences: The first pane covers iOS simulator inventory, requests and lease actions. Frames 1 and 3 also depict the device stream, shared taps and confirmation of a phone wipe. Those flows have separate implementation and verification.
