# Screenshot gallery

A WebKit run (MV-001) over the synthetic hub that photographs every screen and state it can produce, in two themes and three
widths, so a redesign can be compared against what ships today.

## Run

```sh
bun run --cwd apps/client build      # the hub serves apps/client/build/
bun run --cwd apps/client gallery    # about 10 minutes for all 8 passes
bun run --cwd apps/client gallery --grep "dark-1280 "   # one pass
```

If the engine is missing: `bunx playwright install webkit` inside `apps/client`.

The main gallery uses the registered IBM Plex defaults and a separate OpenDyslexic pass. Set `GALLERY_PALETTE=nord` to write under `apps/client/gallery-shots/nord/`. Unsupported palettes fail before capture.

Graphite pictures go to `apps/client/gallery-shots/<theme>-<width>[-dyslexic]/<NN>-<screen>.png` (git-ignored). Passes: dark and light at
800, 1280 and 1600 wide (900 high), and one OpenDyslexic pass (UI-019) at 1280 dark. The theme and typeface are the stored
settings (`anima.theme`, `anima.typeface.*`, and `anima.palette` when `GALLERY_PALETTE=nord` is set) plus the matching `prefers-color-scheme`. Motion is reduced. Pages that scroll are
shot full length; overlays, popovers and the logs panel (fixed to the window) are shot as the window; Settings sections and tall
dialogs are shot as the element.

The gallery uses its own config (`gallery.config.ts`) and files named `*.gallery.ts`, so `test:browsers` never runs it. It uses
the same deny-all proxy as the browser tests; nothing reaches a network.

## Navigation

Run `bun run --cwd apps/client gallery --grep 'navigation-'` to capture the expanded sidebar in Settings,
its crop, Live sessions, the compact bar, and both Hosting sidebar widths (104–109). Phone-only cases
(110–111) use a 390 × 844 touch viewport for Settings and the tap through to Hosting, in both themes and
dark OpenDyslexic. Set `GALLERY_WIDTHS=390,1440` for the preview widths. Widths below 768 select the
phone cases and wider windows select the desktop cases. The other gallery screens keep their existing
viewport and input settings.

## Layout

- `shots.ts`: the passes and the `Screen` type. `screens.ts` joins the lists; `screens-*.ts` hold the screens by area.
- `gallery.gallery.ts`: the one runner. Add a screen by adding an entry to a list; the numbers after it move.
- `steps.ts`: shared navigation and the helpers that hold or fail a GraphQL operation.
- The synthetic hub gained `synthetic/vpn.ts` (a VPN picture and the broker answers) and a `fixtures` option for empty states.

## Screens

| No. | Screen |
|---|---|
| 01-02 | Sign-in; sign-in refused |
| 03-08 | Devices grid (window, scrolled to the end), table, collapsed navigation bar, search, search with no match |
| 09-16 | Filter menus (Status, Tags, Site, Sort) open, then one choice applied for each |
| 17-19 | Logs panel collapsed, Severity filter open, Live sessions popover |
| 20-27 | Add device: empty, invalid, then General and SSH collapsed, then RDP, VNC, Sessions and Files and clipboard open |
| 28-32 | Device overview (gpu-box with metrics, 24 hour range, device without metrics, device with a warning, a Mac) |
| 33-36 | Device Checks tab, check history open, Add check, Edit check |
| 37-41 | Device Sessions, Logs and Settings tabs, Edit, device not found |
| 42-51 | Settings: whole page, each section (Account, Appearance, Notifications, Default check settings, Data retention, API keys, VPN), Plan and billing on a hosted hub with the sample figures of `usage.fixture.ts` (HM-T68), scrolled to the end, scrolled to Notifications |
| 52-59 | Settings dialogs: Add channel, Edit channel (webhook, email, ntfy, Apprise), delete and revoke confirms, invalid retention value |
| 60-68 | VPN: Add a computer (choice, Linux key, Mac registration, registered), Add a router (choice, key), Approve route confirm, status error, loading |
| 69-79 | Sessions: SSH terminal, connecting, files panel, ended, host key modal; VNC; RDP; credential modals (RDP, VNC); certificate modal; two tabs |
| 80-84 | Empty: no devices, no checks, no channels, no API keys, no log events |
| 85-87 | Loading: devices, device, settings (the hub holds the answer) |
| 88-92 | Errors: hub error on devices, device and settings; hub unreachable; socket offline |
| 93 | Sign-in with the hub unreachable |

## Not covered

- **Updates section** and the log folder button: desktop only (UPD-001, CLI-001); the web client the gallery drives never shows them.
- **Files panel with a listing**, upload and download: the synthetic hub does not serve the `/files` tunnel, so the panel shows its
  "file connection could not be opened" state (picture 71). A listing needs a new tunnel fixture.
- **Session recording player and the pop-out window**: no synthetic recording and no pop-out in the web client.
- **Web interface tabs** (Web button: tab, trust page, down page): the web client opens a system tab; a window the gallery cannot photograph.
- **Create API key result and its one-time secret**, **Send test result**: the synthetic hub answers these mutations with empty values.
- **Add device after a successful save and the credential error notice**: the synthetic hub does not store new devices.
- **Wake relay and Wake-on-LAN progress**, **metrics push agent enrolment**: no fixtures.
- **Update banner**: desktop only.
- **Renew key confirmation**: the broker answer is a placeholder, so the dialog shows nothing the picture 49 does not.

## The page Code

Only the desktop application shows the page Code, once named Threads (THR-011), so `threads/threads.gallery.ts` stands in for the desktop
shell (`threads/desktop-shell.ts`): it answers the commands of the shell with the made-up threads of `threads/scenario.ts`,
one in each state that the person meets. It reaches no runner, session file or key store. It runs only when asked:

```sh
bun run --cwd apps/client build
GALLERY_THREADS=1 GALLERY_WIDTHS=800,1440 bun run --cwd apps/client gallery threads
```

Pictures go to `apps/client/gallery-shots/threads/<theme>-<width>/`.

## The Code page at the width of a phone

`code-phone/code-phone.gallery.ts` (TH226) photographs the bots and sessions of the Code page at 390 × 844 and 720 × 900, dark
and light, with touch: the list, the menu of the "+" of Bots, New bot, the import and its review, the start of a session and
Runs on. With the iPhone user agent the stand-in shell answers as the phone app, so the same file also photographs the phone
Code tab with its section Bots and the Home sheet of a bot. `code-phone/answers.ts` answers the documents of bots, sessions,
the hub runner and the import preview with invented data; the synthetic hub answers the rest.

```sh
bun run --cwd apps/client build
GALLERY_CODE_PHONE=1 bun run --cwd apps/client gallery code-phone
```

Phone previews go to `apps/client/gallery-shots/code-phone/<theme>-phone-<320|390|720>/`.
For desktop resizing checks, use `apps/client/gallery-shots/code-narrow-desktop/<theme>-narrow-desktop-<390|720>/`.
These captures retain the desktop window controls even at phone widths.

## The pages of the Code kit

`code-kit`, `code-timeline`, `code-palette` and `code-composer` photograph the pages under `/code-kit`. A build made without
`VITE_ANIMA_SPECIMEN=1` answers each of these pages "Not found" (`src/routes/code-kit/**/+page.ts`), so build with it first.
The other galleries also run on this build.

```sh
VITE_ANIMA_SPECIMEN=1 bun run --cwd apps/client build
GALLERY_CODE_TIMELINE=1 bun run --cwd apps/client gallery code-timeline.gallery.ts
```

Each file runs only with its switch: `GALLERY_CODE_KIT=1`, `GALLERY_CODE_TIMELINE=1`, `GALLERY_CODE_PALETTE=1` or
`GALLERY_CODE_COMPOSER=1`. Pictures go to `apps/client/gallery-shots/<gallery>/<theme>-<width>/`.

## The pictures of the Extensions page

Each built extension shows a picture of its own page in its tile (OD-EXT-NEW-pictures). `pictures/extensions.gallery.ts` makes them from
the sample data of the synthetic hub, never from the data of an operator. It runs only when asked:

```sh
bun run --cwd apps/client build
GALLERY_PICTURES=1 bun run --cwd apps/client gallery pictures
for f in apps/client/gallery-shots/pictures/*.png; do cwebp -q 80 -resize 560 0 "$f" -o "apps/client/static/extensions/$(basename "$f" .png).webp"; done
```

`cwebp` comes from `brew install webp`. Make the pictures again when the page of a built extension changes.

## Seeded Code streaming check

Build the client, then run the opt-in WebKit check in `apps/client`.

```sh
MEASURE_CODE_STREAM=1 bunx playwright test --config browser/gallery/gallery.config.ts stream.gallery.ts --repeat-each 3 --workers 1
```

The fixture injects runner text deltas through the desktop shell on the real Code page. Seed 593 sends 24 bursts. The check samples rendered text on each animation frame, reports the p95 interval between frames whose text changed, and reports the standard deviation of added characters across all sampled frames, including frames with no new text.

On 2026-12-04, the unpaced baseline at 1280 × 900 with default motion measured 84–86 ms p95, 38.86–40.09 characters of standard deviation, and a maximum jump of 130 characters. There were 50–51 visible updates over 119–120 frames in each run. The initial unpaced ceilings were 120 ms and 55 characters.

The paced comparison used the same seed, viewport and on-screen geometry sampler. The ranges summarize three unpaced and four paced WebKit runs.

| Measurement | Unpaced at 6d2a530f7 | Paced |
| --- | ---: | ---: |
| p95 gap between visible updates | 87–90 ms | 21–35 ms |
| Standard deviation of characters added per frame | 38.32–39.17 | 10.59–21.53 |
| Largest on-screen addition | 130–170 characters across 1–2 wrapped lines | 60–81 characters across 1 wrapped line |
| First incremental paint after delivery | 11–12 ms | 17–27 ms |
| Complete burst paint after last delivery | 3–16 ms | 160–171 ms |

The reveal keeps each arrival on a 150 ms schedule. The delay measurement includes waiting for the next browser sample. Completed replies, current text when a reply is reopened, and reduced-motion updates paint immediately. The opt-in gate also checks selection, copying the complete reply, and that switching on reduced motion flushes text already waiting to be drawn. The timing ceilings are 50 ms p95, 25 characters of standard deviation, 120 characters in one on-screen frame, 75 ms to first growth, and 190 ms after the last delivery.

The local history check uses the same built Code page. It loads a runner page above the retained turns, checks that the same prompt stays in place, and switches threads before a delayed response resolves. The Codex session-file case checks that exhausted runner history opens the exact local provider session as a separate excerpt and leaves the live omission count alone.

```sh
GALLERY_CODE_HISTORY=1 bunx playwright test --config browser/gallery/gallery.config.ts earlier-turns.gallery.ts
```

## The sign-in of GitHub Copilot and OpenCode

`GALLERY_SIGN_IN=1 bun run --cwd apps/client gallery --grep sign-in-` photographs the sign-in on this computer (THR-358) in a thread and in
Integrations, with made answers, at 1280 and 390 wide in both themes. The pictures go to `apps/client/gallery-shots/sign-in/`.
