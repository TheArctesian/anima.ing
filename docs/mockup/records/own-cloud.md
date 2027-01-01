# The record of the mockup own-cloud/index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [own-cloud/index.html](../own-cloud/index.html)
- Owner: [cloud-machines.md](../../proposals/cloud-machines.md) (CVM-034 to CVM-036; tasks CVM-T6 to CVM-T8)
- Screens: The dialog [own-cloud](../../../apps/client/src/lib/devices/own-cloud). Part 1 also draws the head and the empty state of the Devices list and its dialog "Add device"
- State: Part 1 approved (operator, 2027-01-01, OD-CVM6 option A, R-NEW-newserverbutton). Part 2 shows the built steps
- Compared: `81ebaff595fb3057276231c6ac4659d66850e439` (2027-01-01), WebKit with the synthetic hub at 320, 390 and 1280 px (quick.spec.ts, several.spec.ts, paste.spec.ts, cloud-draft.spec.ts). Part 2 agrees: the text before an account is connected, the paste, the order, the total and the result. The form of a first account is in the dialog "Add an integration" of Settings, and the order opens in the panel of the cloud when that dialog closes. Part 1 is not built.
- Compared: `bd1cce346b73c6f9fd00e769056f267ddc4815b1` (2027-01-01, CVM-035, OD-CVM6), WebKit with the synthetic hub at 320, 390, 768, 1024 and 1440 px, with and without an account and a device (new-server.spec.ts). Part 1 agrees: the button, the two groups of the dialog and the empty page. Part 2 did not change.
- Compared: `dfdd14d7fb2c09e01ed237ac891748776cde592c` (2027-01-01, ITG-016), by source. The button of a link moved from the folder of the clouds to `$lib/forms`. The layout of these screens did not change, and the browser tests of the clouds passed in WebKit.
- Compared: `e6266b75372ec21e9600f5a8a62d216161b53c83` (2027-01-01, OD-CVM6, ITG-016), by source, after a merge of `dev`. Only the place of the button of a link in the imports changed. The layout did not change, and the browser tests of Devices, the clouds and Integrations passed in WebKit on this commit.
- Differences: In Part 1, a panel narrower than 48rem shows "New server" and "Add device" without their icons, and on a phone the head has one add button. In Part 2 the globe is a drawing, and the price bar does not stay in view; in the app the globe is the one of Devices, and the bar stays at the end of the screen. Under 23rem a size is a row and not a card.
