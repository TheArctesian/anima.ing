# The record of the mockup anima-os-installer.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [anima-os-installer.html](../anima-os-installer.html)
- Owner: [spare-computer-os.md](../../proposals/spare-computer-os.md) OS3-R6, Network and installer presentation correction
- Screens: [Calamares](../../../os/installer/calamares)
- State: Revised after operator rejection; awaiting operator graphical acceptance
- Compared: `cb14c9618` (2026-12-22), OS3-R28 storage exclusions and failure recovery, source comparison. Physical boot and graphical checks remain open. Previous: `66c285c9a` (2026-12-22), OS3-R27 reset preview, drive rescan and storage hints. Offscreen Qt checks covered cancellation, selection, limits, failed scan and retry. Previous: `e1b6db01e` (2026-12-22), OS3-R17 linked storage warning, group selection and cancellation. Checked the native Storage page in an offscreen Qt harness. Previous: `08eb828d6` (2026-12-13), OS3-R26 polish, network status kept on one line: one-row Wi-Fi card with no adapter, singular one-disk text, installer media label, percentage under a text-free bar, one Ready instruction with Shut down primary (mockup edited by hand; native pages syntax-checked and the stylesheet rendered in Qt offscreen). Previous: `275d768b3` (2026-12-12), OS3-R25 deferred design items: red erase button on Review, Network cards with a status colour and a link-style Advanced settings, Storage data-drive section only with a second disk and a collapsed 'Drives not shown (N)' list (headless Chromium screenshots of the mockup; native pages rendered in Qt offscreen, not in a Calamares build). Show password on Account is not drawn: the mockup has no Account screen. Previous: `638063dd7` (2026-12-12), OS3-R25 design review after a VM run of release 20261212075027: Back is a quiet button, one 'No Wi-Fi adapter detected.' line; focus rings, drop-down chevron and check mark rendered with the stylesheet in Qt offscreen (native pages not run). Previous: `5b164806f` (2026-12-08), OS3-R17 Storage reasons (source read, native page not run). Previous: `91ca31ab7` (2026-11-22), branding correction: remove OS Preview labels, retaining accurate unavailable-encryption wording. Previous comparison: `055251596` (2026-11-22). Native Qt Network widgets rendered with synthetic nmcli at 440px and 320px: no adapter, radio off, available networks, empty and failed scans; long SSID remains text and row actions stay inside the narrow viewport. Password dialog and cancellation checked at both widths. Continued review adds grouped icon-led Settings, selected-first disk Review with wrapped identity details, and the Install door/progress note. Settings renders at 480×600/360 with close-revert/Keep/installation lockouts; Review at 760/440/320 widths; the QtQuick Install scene at 1024×560 and 430×240. Final ISO checks are recorded in [network validation](../../research/spare-computer-os/network-layout-2026-11-22.md). Physical Wi-Fi and graphical acceptance remain HT-127.
- Differences: Synthetic design reference. Runtime retains separate Keyboard and Account steps, real network/device data and authorization. No simulated operation ships.

2026-11-24 source polish: native hero motion changed from a continuous loop to a 650 ms entrance, stopping while hidden or reduced-motion is selected. Welcome/completion copy now names the applications/agents node role and first-boot sign-in. Static mockup imagery does not represent a motion measurement; native visual comparison remains deferred.

2026-12-08 OS3-R17: the Storage step shows why a disk is excluded and lists a disk with old LVM or RAID volumes as selectable after a confirmation dialog that says the old volumes are stopped and erased. The mockup now has one such disk and the reason on the excluded row. The native page was not run on a screen; human check HT-328.

2026-12-09 OS3-R21: the Review step has a Graphics row with the GPU profiles that the installer found (for example
"AMD drivers only", or "No GPU drivers needed"); the mockup shows the AMD case. The native page was not built or run
on a screen; the human check of the hardware profiles covers it.

2026-12-13 OS3-R26 text and emphasis polish from the VM run of 20261213062721: Network draws a Wi-Fi card with no
adapter as one title row with "No Wi-Fi adapter detected" on the right; Storage says "Choose the disk to install Anima
OS on." when one disk is eligible and labels the installer USB "Installer media"; Review uses the singular
"I authorize erasing this disk." and "Erase disk and install" for one disk; Install shows "70% · Installing Anima OS"
under a bar with no text; Ready has one instruction (shut down, remove the USB drive, turn the computer on) and Shut
down is the primary button. The native pages were syntax-checked against Qt 6 headers and the stylesheet was rendered in
Qt offscreen; no Calamares build was run.
