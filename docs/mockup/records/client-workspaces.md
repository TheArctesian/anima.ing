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
- Compared: `39c05e6a7` (2026-12-19, H229 of hosted-applications-plan.md), by source and component tests. Opened at `#overview-work`, the link of the Hosting step for the Hub work switch, the Overview opens Device details and puts focus on the heading of the card Work, which is drawn only for a device whose metrics come from the daemon. Opened without it, Device details stays closed. The heading gets the focus ring of the design system. The layout does not change. Nothing else on the page changes.
- Compared: `f75a91c6a` (2026-12-19, H229 after its review), by source and component tests. The Overview opens Device details at `#overview-work` only where the card Work is drawn, for a device whose metrics come from the daemon. For any other device the fragment opens nothing and moves no focus. The fragment is one constant of the client. The layout does not change.
- Compared: `073ba0fc8` (2026-12-19), the merge of dev into H274 (which holds H223 and H229), by reading the source, not by a rendered comparison. On Device detail the two changes touch different files: OS5-A7 of dev changes the status in the device bar and the phone device head, and H229 changes the tab Overview. The merged page shows "Expected offline" with the reason "Restarting, expected back by" and the time until the deadline, and opened at `#overview-work` it opens Device details and puts focus on the heading of the card Work, for a device whose metrics come from the daemon. The mockup draws gpu-box as Up and draws neither the state Expected offline nor the card Work. H223 and H274 change only Hosting screens. Storage, Projects, Builds and Logs do not change. The component tests of both changes pass on the merge.
