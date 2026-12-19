# Four client screens and Storage

- Mockup: [client-workspaces/index.html](../client-workspaces/index.html)
- Owner: [UI plan](../../plans/ui-site-language-plan.md#four-client-screens-and-device-storage), WS-01 to WS-11
- Screens: [Device detail](../../../apps/client/src/routes/devices), [Storage](../../../apps/client/src/lib/metrics/storage), [Projects](../../../apps/client/src/lib/projects), [Builds](../../../apps/client/src/lib/builds/view), [Logs](../../../apps/client/src/routes/logs)
- State: Approved for implementation on 2026-12-16. Native checks remain open.
- Compared: `c456cdc20` (2026-12-16). Chromium and WebKit covered the device to Logs path, Storage, project history navigation and event selection. Component tests covered desktop Builds.
- Differences: Storage shows used and free space and a separate Docker read. The cards label partial activity. The forge opens file patches. Timeline and export cover loaded events. Release controls retain the current permissions.
- Compared: `e83f84fd1` (2026-12-16). Reviewed the source against the same layouts after aligning chart gutters and restoring WebKit keyboard navigation under NAV-005.
- Compared: `f6c67b3d8` (2026-12-16). Storage adds measured folders to the allocation table, Logs counts the full interval and Projects uses daily totals with bounded file excerpts. Checked the existing desktop and phone layouts.
- Compared: `6bad57c62` (2026-12-16). Storage keeps the capacity breakdown and adds an inline folder selection above it. Chromium and WebKit exercised selection, reload, pause, automatic restore and the narrow layout.
- Compared: `7a101b1c2` (2026-12-16). Storage adds directory navigation inside Edit folders. Chromium and WebKit exercised a nested folder selection and the existing narrow layout.
- Compared: `5078f5334` (2026-12-16). After merging dev, the overview refresh and mobile file controls match the upstream versions. The storage picker remains inside the existing capacity view.
- Compared: `382b1911d` (2026-12-16). Folder controls keep the saved selection during pause. The Logs export follows filters and History checks all job pages. Chromium and WebKit exercised the workspace layouts.

- Compared: `0ef63b890` (2026-12-17). The combined Overview retains update and Storage controls. Project history keeps pagination alongside the build attempt timeline.

- Compared: `18f253ccd` (2026-12-17). The Projects panel shows the source recovery row from Projects v2, frame 6, below the Hub history. Desktop releases keep their own controls. Synthetic panel checks only. Native checks remain open.

- Compared: `bfe32f03e` (2026-12-17). The Projects build history uses Projects v2 frame 5 for exact source inspection. Synthetic WebKit checks only. Native checks remain open.

- Compared: `dd7f1a3ba` (2026-12-17). Projects v2 frame 5 keeps the source and target controls in order. The form clears the commit on a repository change. WebKit checked both themes at 1280 px, a conflicting pin at 390 px and unknown placement at 360 px. Synthetic data only. Native checks remain open.

- Compared: `068aa9a5e` (2026-12-17). In frame 5 the selected node name and checkout details wrap together on narrow screens. WebKit showed one complete label at 390 px and a single line where it fit. The native control still receives input. Synthetic data only.

- Compared: `be4594b37` (2026-12-17). In frame 5 the picker shows Automatic placement after the operator deselects an unavailable node. WebKit checked this change at 390 px and in both themes at 1280 px. No pin was saved.
- Compared: `d583ee82c` (2026-12-17, TH232). The Devices layout stays the same. Enrollment waits for the native preference before updating the existing control.
- Compared: `07290349f` (2026-12-18, A2ad). Devices keeps the existing enrollment control and waits for the saved preference. Projects retains source recovery below history, exact inspection and the placement picker from Projects v2. Compared the combined source against the workspace layouts. Native verification remains open.
- Compared: `f43a387b8ea80cca5525eea63752938c929061d6` (2026-12-18, U7), by source and component tests. The Daemon line of the About card gets the link "Update available" to Settings, Machine updates, only while the hub says that the machine can take a release. Nothing else on the page changes.
- Compared: `5c57106b7` (2026-12-18, OS5-A7, R-905), by source and component tests. A device with a restart notice that is ahead shows the status "Expected offline" (DEV-006 order 2) and the reason "Restarting, expected back by" with the time, in the calm look of Maintenance, until the deadline. The mockup draws no device in that state. The device bar shows it. Nothing else on the page changes.
- Compared: `353713eb9e4ffb1cf17da9b9a1d5ef21c75bf0ad` (2026-12-18, TRL-T3 of connectivity-lessons-plan.md; RA-075, TRL-004), by source and component tests. The settings tab of a device: the line under the MAC address setting says where the saved address came from ("Reported by this device's daemon." or "Typed in these settings."). The Wake status line names the device that sent the packet and the way. Text only; no layout changes.
- Compared: `1b66c0503` (2026-12-19, the merge of `dev` into the branch of connectivity-lessons-plan.md), by source. The comparison of OS5-A7 (`5c57106b7`) and those of TRL-T3, TRL-T4 and TRL-T5 above hold together: OS5-A7 changed the status of a device that restarts (Expected offline) in the device list and the device head; the TRL tasks changed the settings of a device (the MAC address and Wake lines) and the remote desktop session. The merge adds no layout of its own. The layout of the mockup does not change.
