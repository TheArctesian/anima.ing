# The record of the mockup anima-os-installer.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [anima-os-installer.html](../anima-os-installer.html)
- Owner: [spare-computer-os.md](../../proposals/spare-computer-os.md) OS3-R6, Network and installer presentation correction
- Screens: [Calamares](../../../os/installer/calamares)
- State: Revised after operator rejection; awaiting operator graphical acceptance
- Compared: `275d768b3` (2026-12-12), OS3-R25 deferred design items: red erase button on Review, Network cards with a status colour and a link-style Advanced settings, Storage data-drive section only with a second disk and a collapsed 'Drives not shown (N)' list (headless Chromium screenshots of the mockup; native pages rendered in Qt offscreen, not in a Calamares build). Show password on Account is not drawn: the mockup has no Account screen. Previous: `638063dd7` (2026-12-12), OS3-R25 design review after a VM run of release 20261212075027: Back is a quiet button, one 'No Wi-Fi adapter detected.' line; focus rings, drop-down chevron and check mark rendered with the stylesheet in Qt offscreen (native pages not run). Previous: `5b164806f` (2026-12-08), OS3-R17 Storage reasons (source read, native page not run). Previous: `91ca31ab7` (2026-11-22), branding correction: remove OS Preview labels, retaining accurate unavailable-encryption wording. Previous comparison: `055251596` (2026-11-22). Native Qt Network widgets rendered with synthetic nmcli at 440px and 320px: no adapter, radio off, available networks, empty and failed scans; long SSID remains text and row actions stay inside the narrow viewport. Password dialog and cancellation checked at both widths. Continued review adds grouped icon-led Settings, selected-first disk Review with wrapped identity details, and the Install door/progress note. Settings renders at 480×600/360 with close-revert/Keep/installation lockouts; Review at 760/440/320 widths; the QtQuick Install scene at 1024×560 and 430×240. Final ISO checks are recorded in [network validation](../../research/spare-computer-os/network-layout-2026-11-22.md). Physical Wi-Fi and graphical acceptance remain HT-127.
- Differences: Synthetic design reference. Runtime retains separate Keyboard and Account steps, real network/device data and authorization. No simulated operation ships.

2026-11-24 source polish: native hero motion changed from a continuous loop to a 650 ms entrance, stopping while hidden or reduced-motion is selected. Welcome/completion copy now names the applications/agents node role and first-boot sign-in. Static mockup imagery does not represent a motion measurement; native visual comparison remains deferred.

2026-12-08 OS3-R17: the Storage step shows why a disk is excluded and lists a disk with old LVM or RAID volumes as selectable after a confirmation dialog that says the old volumes are stopped and erased. The mockup now has one such disk and the reason on the excluded row. The native page was not run on a screen; human check HT-328.

2026-12-09 OS3-R21: the Review step has a Graphics row with the GPU profiles that the installer found (for example
"AMD drivers only", or "No GPU drivers needed"); the mockup shows the AMD case. The native page was not built or run
on a screen; the human check of the hardware profiles covers it.
