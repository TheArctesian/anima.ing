# The record of the mockup own-cloud/index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [own-cloud/index.html](../own-cloud/index.html)
- Owner: [cloud-machines.md](../../proposals/cloud-machines.md) (CVM-034 to CVM-036; tasks CVM-T6 to CVM-T8)
- Screens: The dialog [own-cloud](../../../apps/client/src/lib/devices/own-cloud). Part 1 also changes the Devices list and its dialog "Add device"; those are not built
- State: Proposed. Part 1 waits for the operator
- Compared: `81ebaff595fb3057276231c6ac4659d66850e439` (2027-01-01), WebKit with the synthetic hub at 320, 390 and 1280 px (quick.spec.ts, several.spec.ts, paste.spec.ts, cloud-draft.spec.ts). Part 2 agrees: the text before an account is connected, the paste, the order, the total and the result. The form of a first account is in the dialog "Add an integration" of Settings, and the order opens in the panel of the cloud when that dialog closes. Part 1 is not built.
- Compared: `dfdd14d7fb2c09e01ed237ac891748776cde592c` (2027-01-01, ITG-016), by source. The button of a link moved from the folder of the clouds to `$lib/forms`. The layout of these screens did not change, and the browser tests of the clouds passed in WebKit.
- Differences: Part 1 is drawn before the screens. In Part 2 the globe is a drawing, and the price bar does not stay in view; in the app the globe is the one of Devices, and the bar stays at the end of the screen. Under 23rem a size is a row and not a card.
