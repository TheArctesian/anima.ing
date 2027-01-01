# The record of the mockup anima-os-console.html

2026-11-24 migration inventory: the legacy workload report now presents network names, drivers, internal routing, DNS state and subnets from the authenticated inventory. Missing network data is shown as unavailable, independently of an empty network list. The synthetic reference was regenerated; installed acceptance remains open.

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [anima-os-console.html](../anima-os-console.html)
- Owner: [spare-computer-os.md](../../proposals/spare-computer-os.md) Sections 14–16, OS3-R6/R7
- Screens: [installed console](../../../os/console)
- State: P2 implementation in progress; hero lock surface and read-only Docker workload view; graphical/VM acceptance deferred by operator
- Compared: `55b4e80383` (2027-01-01), the focus stays on the place of the files when the page is drawn again: `mockup.py` rebuilt the reference and the browser suite passed. Previous: `21516fb086` (2027-01-01), OS3-R42: Home and Drives say that the server cannot save until a restart: `mockup.py` rebuilt the reference from the console files with no difference and the browser suite passed in its second run (the first stopped once in Bring over, cause not found), with the new state also at phone width. The sample server is well, so the reference does not show that state. Previous: `02d6048f97` (2027-01-01), OS3-R42: two-drive protection on Drives and the warning at the top of Home: `mockup.py` rebuilt the reference from the console files with no difference and the browser suite passed, with each state also at phone width. Previous: `f25e235572` (2026-12-30), the server Home, Drives and Backups together with "Check this machine", which is the first part of Diagnostics & recovery; the Backups page also shows the work of a real server: `mockup.py` rebuilt the reference from the console files and the browser suite passed. Previous: `9846e6c9c0` (2026-12-29), the Backups page: `mockup.py` rebuilt the reference from the console files and the browser suite passed, with the page also at 390 × 844 and 320 × 568. Previous: `7f572a042a` (2026-12-29), the server Home and the Drives page: `mockup.py` rebuilt the reference from the console files and the browser suite passed, with both pages also at 390 × 844 and 320 × 568. Previous: `35dfeec4f` (2026-12-29), OS3-R30: the part "Check this machine" at the top of Diagnostics & recovery; `mockup.py` rebuilt the reference and the browser suite passed. Previous: `4a6d6c5f9` (2026-12-13), OS3-R26 polish: labelled footer actions (icon-only below 800 px), Workloads empty state and styled selects, work-admission notice hidden while clear and not enrolled, even lock text; `mockup.py` rebuilt the reference and the browser suite passed. Previous: `275d768b3` (2026-12-12), OS3-R25 deferred items: first-boot lock welcome, one primary action on the connect card with 'Use your own hub' as a quiet link, the Workloads command cluster and hosting command block, a bottom scroll shadow; `mockup.py` rebuilt the reference and the browser suite passed with 1366 × 768 and 1536 × 864 at scale 2.5 added. Previous: `638063dd7` (2026-12-12), OS3-R25 design review: lock screen says Owner password, an empty unlock answers in place without a browser bubble, the error line keeps its space, a disabled primary button looks disabled (browser checks at all sizes). Previous: `d6ac5cb37` (2026-12-12), Show password in the Wi-Fi dialog (OS3-R25): `mockup.py` rebuilt the reference from the console files and the browser suite checks the switch. Earlier `cfaba404b` (2026-12-09), the hardware part of Diagnostics & recovery (OS3-R21). Earlier `d4f19e109` (2026-12-08). The generated reference was rebuilt from the console files with `mockup.py`; the browser suite checks the same files at 320 × 480, 640 × 480, 800 × 600, 1280 × 800, 800 × 1280 and 1920 × 1080. The page parts, layout primitives, portrait column, sticky dialog footer, skip link and 44 px targets are new; numbers are in [console components](../../research/spare-computer-os/console-components-2026-12-08.md). Earlier `9e9bf930a` (2026-12-02). The generated stylesheet matches the console. At 320 × 480 with IBM Plex, the compact hero and both lock actions fit and the battery badge clears the heading. Packaged Linux Qt repeated the geometry check at 1× and 2× with synthetic transport. [Compact hero evidence](../../research/spare-computer-os/redesign-implementation.md#compact-lock-screen-hero-2026-12-02). Earlier `e2fce83c8` (2026-11-27). Source comparison against the installed console reference. The two embedded style blocks match style.css and lock-screen.css byte for byte apart from outer whitespace. The installed lock, Overview, Storage, and terminal checks are recorded in the redesign implementation notes. Previous comparison. Local redesign work (2026-11-23): packaged hero added to the lock screen with a bounded entrance and reduced-motion override; existing native screen-off/authentication retained. Overview uses the existing display icon. Workloads reads system Docker through the authenticated Rust session and shows bounded stdout/stderr logs; no renderer socket access. Powerline shell theme is packaged separately. Current changes are not visually or VM-qualified. Previous: `2439c49aa` (2026-11-22): the lock dialog exposes a labelled Turn screen off action without unlocking; the footer shows its label too. The regression failed on the previous UI and passes after the fix. Synthetic Chromium checks cover locked action dispatch without unlock/restart/shutdown, 320×480 lock-dialog bounds, and the existing responsive suite. Lock and footer screenshots were inspected. Native screen-power behavior is unchanged and physical acceptance remains HT-127. Previous: `14ec3f1cd` (2026-11-22): private SSH/RDP enrollment wording follows the installed console. The existing one-click browser sign-in is retained, QR/code is in its isolated native window, enrollment-code entry is explicit, and screen-off is available in the footer and Display settings. Branding now says Anima OS. Previous Network comparison: `86eea378a` (2026-11-22), same HTML/CSS/JavaScript with synthetic transport and packaged IBM Plex font. Network states, inline scanning/navigation, open/secured connection requests, adapter changes and lock during a scan pass browser checks. Twenty screenshots cover 1280×800, 800×600, 640×480, 800×1280 and 1920×1080, plus network states and a 320px long-name stress check. Final ISO checks are recorded in [network validation](../../research/spare-computer-os/network-layout-2026-11-22.md). This is not physical or live-account acceptance.
- Differences: Mockup auto-unlocks with synthetic account, device, battery and diagnostic readings; its sign-in and update responses are simulated. Runtime starts locked, uses authenticated local transport and observed system facts. No arbitrary network editing or work-readiness capability is implied. Font fidelity depends on IBM Plex Sans being installed; the appliance packages that font. Regenerate with `python3 os/tests/console/mockup.py`.

2026-11-24 source update: Workloads separates system Docker containers from managed workspace and build receipts. Recorded states are explicitly not live readiness; unavailable inventory is not presented as empty. Managed coding logs remain in Code. The synthetic reference was regenerated with a workspace receipt. No rendered comparison or runtime acceptance was performed; validation is deferred by operator direction.

2026-11-26 workspace storage. Workloads shows the observed storage used
beside the recorded quota. The synthetic browser fixture also verifies that
an unavailable sample clears the measurement and leaves the quota visible.
Installed verification remains open.

2026-11-26 update progress. The rendered fixture delivers an old progress
reply after staging and checks that Overview retains the completed update.
During a second transfer, it locks and unlocks the console and verifies
that the console observes the existing operation. Installed verification
remains open.

2026-11-26 activation window. Download a synthetic release in OS updates
to see the UTC scheduling form and the saved window. The browser fixture
checks approval of the displayed release and cancellation by the saved
window identity. Installed activation remains open.

2026-11-26 window admission. The reference shows the scheduled pause in
Workloads and links to Updates. Maintenance shows a separate action to
clear a manual pause when both apply. The scheduling dialog explains
which work can continue and when the pause takes effect.

2026-11-24 recovery projection: the Workloads surface shows a warning while managed admission awaits boot reconciliation, independently of Docker inventory. The synthetic fixture marks recovery complete. Source artifact regenerated; no rendered acceptance.

2026-11-24 migration discovery: Workloads now opens a local-account chooser and a read-only Podman container/volume report with unresolved cutover prerequisites. The synthetic artifact has the same controls. No browser or migration acceptance run.

2026-11-24 remote transport projection: header and lock surface show aggregate RDP/VNC connection observations; private access has protocol-specific disconnect confirmations. No authenticated identity is inferred from TCP counts. The artifact was regenerated with zero observed synthetic connections; graphical/runtime qualification is deferred.

2026-11-24 synthetic network report acceptance: actual rendered controls, topology, markup escaping and missing/empty network states passed in the headless Chromium suite. The 1280×800 inventory screenshot was inspected. Host fallback fonts were used; installed Qt, account data and migration remain unqualified.

2026-11-24 runtime ownership report: the legacy report now shows observed storage paths and expandable outer UID/GID ranges, with a warning for missing observations. The source artifact was regenerated. Rendered synthetic checks passed (`redesign-20261124-ui-runtime-mappings-02`); the expanded report was visually inspected. Real rootless mapping composition and migration acceptance remain open.

2026-11-24 build-stage observations: Workloads renders closed worker-stage labels separately from durable build status, including failed and unavailable observations. The source mockup was regenerated; synthetic rendered acceptance passed in `redesign-20261124-ui-build-progress-01`. This is not a real Railpack or installed-node acceptance result.

2026-11-24 hero framing: the lock artwork uses a height-bounded crop so the site-derived particle shape occupies the available art area; the canvas uses the same aspect-preserving transform as the still. Synthetic acceptance covers normal/reduced motion, relock, cancelling motion when the preference changes, portrait and short-display control bounds. Wide and portrait screenshots were inspected in `redesign-20261124-ui-hero-03`. The source reference was regenerated. Installed Qt hero rendering and performance remain unqualified.


2026-11-25 maintenance review: the restart, shutdown, update and rollback dialogs show observed workload blockers and offer a cancellable hold on new work. The installed-console reference was regenerated. The synthetic interaction check covers a blocked restart, a hold that survives reopening the review, explicit confirmation after the workload clears, and cancellation by receipt identity. Installed acceptance remains open.


2026-11-25 source build handoff: maintenance review now lists accepted source pipelines independently of active reservations. The installed-console reference was regenerated and exercised through the synthetic console fixture. Installed acceptance remains open.

2026-11-25 console continuity. Overview uses the design study's home outline. The standalone reference includes immediate lock cleanup, particle reversal, inert dialog dismissal and measured-value crossfades. The synthetic fixture exercised these paths. Installed Qt, physical screen-off and hardware motion acceptance remain open.

2026-11-25 update approval. The local maintenance dialog shows the staged release on activation and the exact previous boot target on rollback. The synthetic check changes the available release during review and verifies that confirmation retains the original selection. The installed restart journey remains open.


2026-11-25 application terminal: the Workloads row opens a scoped confirmation
before forwarding the selected container and account to the native console. The
synthetic console exercised the actual review and confirmation controls.
Installed password, PTY and lock behavior remain open.

2026-11-25 local console actions: Activity shows recent privileged-console
receipts with the authenticated local account, time and reported outcome.
Older records are expandable. The synthetic reference was regenerated with
a sample receipt. Installed reboot and lock-boundary acceptance remain open.

2026-11-25 private remote access: the dialog distinguishes the saved port
choice from the local protocol observation. Check again refreshes the
observation without editing the choice. The synthetic reference uses
simulated local protocol results. Installed private-link sign-in remains open.

2026-11-25 telemetry projection: the installed console reads the unprivileged
Rust observer's snapshot. The Overview distinguishes collecting from
unavailable readings and clears battery badges and graphical counts when
the snapshot expires. The source reference uses synthetic telemetry.

2026-11-26 Hosting setup. Workloads shows local setup and service state with
the administration-terminal shortcut where a command is needed. The
synthetic reference shows a running local service. Browser fixtures also
cover the setup and recovery instructions and a retained pairing.

2026-11-26 build diagnostics. Workloads and Activity open the selected
build's retained worker stage and two searchable streams. The generated
reference includes a synthetic failed detection and diagnostic text.
Installed qualification remains open.

2026-11-26 local work admission. Overview and Workloads name the
current hold on new agent and build work. The synthetic reference shows
a hosting memory-pressure hold with the Docker inventory still visible.

2026-11-26 Docker health. The Workloads reference shows an unhealthy
Compose service and its project count. The browser fixture verified the
Health filter, whole-project counts and recovery on refresh.

2026-11-26 storage capacity. The Storage reference shows the system
filesystem, a synthetic mounted data volume and the physical disks.
The browser regression also covers unmounted, conflicting, empty and
unavailable observations.

2026-12-08 components and fluid layout (OS3-R19). The console is built from
shared page parts and layout primitives. Navigation is one column, with the
page list as a row, in portrait and on narrow screens. Targets are 44 px,
the dialog has a sticky action footer, and a skip link opens the page. The
numbers before and after are in
`docs/research/spare-computer-os/console-components-2026-12-08.md`. The
generated reference was rebuilt from the same files.

2026-12-09 hardware report (OS3-R21, AOS-048). Diagnostics & recovery has a Hardware part with the installed set, the GPUs found and each start-check warning with its reason and id. Overview shows a notice that links to it. The part is read only. The generated reference was rebuilt from the console files with `mockup.py`; it shows no report, as the synthetic console has none. The browser suite (`hardware.mjs`) covers a missing report, a report with warnings, escaped reasons and a report that becomes unreadable. Installed acceptance remains open (HT-358).

2026-12-29 machine report (OS3-R30, AOS-048). Diagnostics & recovery starts with the part "Check this machine": one action, a count of the problems and of the checks with no answer, and ten results with the problems first. A result that is not OK shows its reason and its help link as text, because the console opens no web page. "Could not check" has its own word and colour and is never shown as OK. The rows below it did not change. The generated reference was rebuilt from the console files with `mockup.py` and shows the synthetic report after "Check now". The browser suite (`machine-check.mjs`) covers the order and the count, a report with no fault, an unknown state, a failed check and the lock. Installed acceptance remains open (HT-543).

2026-12-29 server Home and Drives. The first page is now Home and the Storage
page is now Drives; their saved names stay `Overview` and `Storage`. Home has
one headline with what was not checked, then Needs you, one list of long work,
apps, drives, agents, readings, remote access, and backups as not set up.
Drives shows the health of each drive with its reason, what fills the system
drive, what could not be measured, and what a failure costs. It only reads and
offers no protection. A system without the new operations gets both pages from
the reads that it has, and then Home never says that nothing needs a person.
The footer icons are visible again below 800 px. The console has one dark
appearance, so there is no light comparison. The reference shows a synthetic
busy server, the same one on each page. Each need is one row with one link, and
drive health and waiting sessions each come from one read, so Home and Drives say
the same. A good drive result that is old is shown only with its age. The answers
of an installed system were not compared.

2026-12-29 Backups. A new page between Drives and Settings shows the last good
copy, the next one, where the copies go, what is copied, and always what is not
backed up yet, with a count for each kind whose names are known. It is green
only after a recent complete copy with nothing left out by accident. Setting up
a USB drive shows the recovery key once and asks for it back; the key leaves the
page at the end of the step, on lock and on leaving. Files come back in a new
shared folder beside the live ones, and the page never offers to replace
anything; server settings go into a folder for an administrator. "Back up now"
is one job for everything on a drive. A person who lost the key can make a new
one, and a drive that holds copies can be used again. A replacement server opens
the copies of an earlier one read only, and asks for its key again after a
restart; "the old server is off" is a confirmation of its own. A test of the
copies names each thing that was only sampled or not tested. The backups card on
Home uses the same words. A system without the operations or without the backup
program says on both pages that it cannot make copies. The reference shows a
synthetic healthy server, and its answers are the samples of
`crates/anima-os-backup`. Nothing was compared with an installed system or a
real drive.

- Compared: `fee08afe9a7fce1fa870f0c5fce5e229ece3fd23` (2026-12-31, OS3-R38). Sharing and the people of a copy: `mockup.py` made the reference again from the console files; what was run and looked at is in the entry of 2026-12-31 below. Previous: `522b5f9ea033f486cac46376a822fe014ab132aa` (2026-12-30, OS3-R36, OS3-R37). The new pages Folders, one folder and Bring over, and "Paused" and "Cancelling" in the list of work: `mockup.py` made the reference again from the console files. The browser suite passed on `6b9625d745` in Brave, with the pages also at 390 px, at 200% text and with light test colours. The suite also passed in Chromium on GitHub on `64771c5a7f`, whose console files are those of this commit (run 52780108591). Nobody looked at the pages of this commit drawn. The navigation shows icons only below 620 px, on each page.

2026-12-31 Sharing (OS3-R38). Folders has a link to the new page Sharing: the state with the next step, the people with their folders, the home network, and the address to type on a Mac, Windows and Linux when sharing is on. The page of one folder says who can open it. In Backups, a copy of the server has "People in this copy". `mockup.py` made the reference again from the console files, with a synthetic home of two people. What was run: the new checks in `sharing.mjs` and the older checks of Folders, Bring over and Backups, in a simulated page (jsdom) that has no layout, no styles, no pictures and no memory reading. So widths, 200% text, colours, the size of targets and the search of the memory for a password were not checked. The browser suite did not run on these files. A session then looked at Sharing (on, and no network), Add a person, Change the folders, Choose the home network and Bring people back, drawn at 1280 × 800 with sample data in the browser of the Claude app, and at Sharing at 390 px; after that "How to connect" moved under People. Nothing was compared with an installed system. After a review of the same day the pages have the state "Open connections could not be ended", a sentence for each case that is not known, and a notice for a list from before; `mockup.py` made the reference again, and nobody looked at these changes drawn. The browser suite then passed in Chromium on GitHub on `32c2fd78e2`, with widths, 200% text and the search of the memory (run 52889968492).

2026-12-31 What the server does with the folders by itself (OS3-R39). Folders and the page of one folder say when a change is not finished or waits for sharing, and read the list again until it is. After a late answer to "Add a restore point" the page takes no second one before the folder was read again. The list says when the drive has little space, with the next step; the page of one folder says when the last daily restore point was made, why one was not, and how many went to make space. When all is well there is only the time of the last daily point. `mockup.py` made the reference again from the console files; its sample server is well, so it shows none of the notices. What was run: `folder-state.mjs` and the older checks of Folders, Bring over, Sharing and Backups, in a simulated page (jsdom) that has no layout and no styles. The browser suite then passed in Chromium on GitHub on `a5fb048302` (run 52900970498). A session looked at the list of Folders with both notices at 1280 px and 390 px, and at the card of the restore points at 390 px, drawn with sample data. Nothing was compared with an installed system.
