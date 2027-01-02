# Console presentation checks

Run from the repository root with Bun and Chromium available:

```sh
bun os/tests/console/run.mjs /tmp/anima-console-review
```

Set `ANIMA_TEST_CHROMIUM` to the full browser executable path when `chromium` is
not on PATH. On macOS, use the executable inside the installed test browser's app
bundle directly; a symlink outside the bundle can prevent sandboxed helper processes
from loading their framework. The runner always creates a disposable browser profile.

The maintenance checks review a blocked restart, pause new work, reopen the review and cancel the exact drain. The workload checks open the legacy inventory through its rendered controls and
verify network topology, escaped network names, and missing versus empty reports.
The Docker inventory check covers Compose grouping, service rows, the running
count, standalone containers, narrow layouts, per-container logs and keyboard
focus when changing or refreshing views. The application terminal check
still exercises the exact-target review.
Managed projects expose the application ID from the native inventory. An
unavailable member record keeps the group visible and withholds that ID.
The state and Docker ownership filters preserve those whole-project
summaries. The refresh scenario covers a delayed read, a retained snapshot
with its original timestamp after failure, recovery on retry, and disposal
of a late reply after lock.

For the appliance's actual typography, set `ANIMA_TEST_FONT_DIRECTORY` to the Nix `ibm-plex` package's `share/fonts/truetype` directory. The runner copies only its Light, Regular and Medium faces into a temporary fixture; it does not install fonts or change desktop settings. Without this variable the report explicitly records the host fallback.

The test runs the actual console HTML/CSS/JavaScript with a synthetic QWebChannel transport. It opens its own temporary headless Chromium profile and removes that profile after the run. It uses only a local file page and local debugging connection; no account provider, backend, network change, enrollment, reboot or update is invoked.

The OS source workflow runs this command with Bun 1.3.14, the Ubuntu runner's
Chrome and IBM Plex from the OS's pinned Nixpkgs. Its
`os-console-presentation` artifact contains the synthetic screenshots and
results produced before the workflow step finished.

The runner captures all eight destinations at 1280×800, 800×600, 640×480, 800×1280 and 1920×1080. Activity checks cover service timestamps, the local account and action outcome, escaping account labels, incomplete history, the link to diagnostics and clearing the page on lock. The Needs you checks cover the Overview link, workspace identity, incomplete observations and a cleared request count. The 320px check covers icon names, tooltips, touch target height and a long unbroken network name. The runner also checks sign-in, Settings back focus, Wi-Fi scan and connection behavior, update progress across navigation and completed motion cleanup. Lock checks open Storage during a navigation transition, then verify that the lock clears both pages immediately and that unlock reloads the selected page. Motion checks exercise hero reversal, screen-off without particle rendering, inert dialog exit with focus return, and a crossfade between two synthetic resource samples. `results.json` records the fixture scope and typography. Appliance, accessibility, real-account and hardware acceptance use separate checks.

`folders.mjs` and `bring-over.mjs` check the Folders page, the page of one folder and Bring over against `folders-fixture.js`, which refuses an argument that the session does not know. They cover the failed, empty, older-system and unknown states, hostile names, typed confirmations, focus after a refresh, and that the password of an old server is not in the page, the console output or the memory after use. `looks.mjs` takes the pictures of these pages, also at 200% and with the light colours of the design system, which the console itself does not use.

`folder-edges.mjs` checks what these pages cannot show or send as it is: control marks in names, something that changed since the person looked, hidden system files, a list that fails beside a running copy, and a request over the limit of the session. `bring-end.mjs` checks the end of a copy and a source that is not any more what the person agreed to. `folder-answers.mjs` shows the pages with answers of the real programs, which `folder-answers.json` holds, and fails when the fixture lacks a member that they have. `run.mjs` sets one locale for the browser, so that a time has the same form on every computer.

`folder-state.mjs` checks what the server does by itself: a change that is not finished and the reading that goes on until it is, a late restore point that must not be made twice, the daily restore points, and little space on the drive. It reads the Rust sources and fails when the program has a state or a reason that the page does not know, when the fixture lacks a member, or when the page waits for a sentence that the session does not say.

`sharing.mjs` checks the page Sharing, who can open one folder, and the people in a copy of the server, against `sharing-fixture.js`. It covers each state, a late answer and a second try, two clicks, hostile names, the warning before access is taken away, the keyboard and narrow widths, and that no password is in the page, the console output or the memory after use. It also reads the Rust sources of the session and fails when the fixture or the page has a sentence that the session does not say. `sharing-faults.mjs` checks what these pages say when something fails or comes late: connections that could not be ended, a list from before, a dialog that would open after its page was left, the answer of a form beside a new look at the networks, and a router that is silent for a moment.

`ANIMA_UI_SOURCE` may point to a captured earlier console directory for a before/after behavioral comparison without editing the checkout. `fixture.js` is test-only and is never copied into the appliance console package.

The motion fixture also supplies the installer preference at page startup, checks that the first lock screen uses the still hero, and verifies that Follow system takes precedence after reload. The installer NixOS fixture checks the saved setting on the target filesystem.

The machine report checks press "Check now" and read the synthetic report: the problems come first, a check with no answer is never shown as OK, a failed or unknown report replaces the earlier one, and a lock removes it.

Update review checks that the console displays the selected release or previous system and submits the revision it reviewed when the staged release changes before confirmation.

The activation window check sets a non-UTC browser time zone, submits the
displayed UTC values for the staged revision and cancels by the saved
window identity. It records a screenshot of the scheduled state.

Update progress checks hold an in-flight status reply until after staging.
The completed release stays visible when that reply arrives. A second
transfer locks the console during progress and checks that unlock reads
the existing operation through staging without resubmitting the download.

Display settings use two synthetic outputs with distinct orientations. The browser checks the initial value, selection focus, exact preview target, and the form after keeping or reverting a preview.

The Backups checks (`backups.mjs`) use a synthetic backup program
(`backups-fixture.js`) that answers with the samples of `crates/anima-os-backup`,
moved to the present, and with work made from `crates/anima-os-session/samples/backup-jobs.json`,
which a test of the session compares with its own answer, with a nearly full drive where a copy did not fit. It refuses unknown arguments and a second copy at the same
time, as the real one does. The checks cover the words and the one next step of
each state, a lost key, a place that needs its key again, that only a recent complete copy is green, the whole set-up with real
key presses, restore, takeover, and failed reads. They search the document, the
fields, the storage, the address, the console output and a snapshot of the memory
for a planted recovery key after each way out of its step.

The Home checks (`home.mjs`) run the page for an earlier system, for a quiet
server and for a busy one (`fixture.busyServer()`). They cover the headline,
what was not checked, the order of the long work, failed, old and incomplete
reads, the controls of the earlier first page, and keyboard focus over a redraw.
The Drives checks (`drives.mjs`) cover the reason, temperature and wear of each
drive, unknown and old readings, the measured and unmeasured space, and the
warning without protection. Both pages are also checked at 390 and 320 pixels.
Both pages must give the same sentence for drive health and for who waits, and
each need is one row with one link. The system says how old a drive reading is
(`age`); an old good result is shown only with its age.
The fixture has the members and values that the local session sends. `home` is
compared with the sample that the session and the client share
(`apps/client/src/lib/server-home/console/home.json`); `drives` and `usage`
follow the Rust types by hand. The checks do not run that session.

The two-drive checks (`two-drives.mjs`) cover each state on Drives and on Home, the
way from the choice to the erase with the last four characters, adding a drive
back, each kind of refusal, the progress and its announcements, and a reading from
before a start on one drive, and a server that cannot save until a restart. They read the Rust sources: a refusal, failure,
warning or step without words on the page fails, and so do words without a code.

Regenerate the standalone synthetic design reference after changing presentation:

```sh
python3 os/tests/console/mockup.py
```

The reference embeds the same presentation source and fake transport. It auto-unlocks with a synthetic account. Its title and session label distinguish it from the installed product.
