# Tailscale: admin console and apps

Checked 2026-12-23. Client 1.106 line (latest repo release v1.106.7, 2026-12-16).

## What it is

An admin console (console.tailscale.com since July 2026), native apps and a small per-device web page. Flat and quiet: warm greys, a periwinkle blue, Inter, soft 6 px corners, thin borders. Console: React and Tailwind v4 (shipped CSS), Radix for accessible parts (2024 post). Device web page: React 18, Radix, Tailwind 3. Android: Compose Material 3. macOS and Windows have a windowed UI (searchable list plus detail pane; Windows is beta).

## Theming

- Two layers of CSS variables: numbered ramps stored as bare RGB channels, then role names (`--color-text-muted`, `--color-bg-app`) that point at a step.
- `.dark` on `<html>` redefines the roles and shadows.
- The choice is Light, Dark or System (default), kept in `localStorage`. An inline head script applies it before the app loads. `color-scheme` is declared.
- Transitions are switched off during a theme change.
- No high-contrast or user themes found.
- The open-source device web page is light only.

## Tokens

Console production CSS. Ramp names in brackets.

| Token | Light | Dark |
|---|---|---|
| bg-app | #F7F5F4 (gray-100) | #181717 (gray-1000) |
| bg-base | #FFFFFF | #1F1E1E (gray-900) |
| border-base | #EEEBEA (200) | #2E2D2D (700) |
| border-interactive | #DAD6D5 (300) | #444342 (600) |
| text-base | #232222 (800) | #F7F5F4 (100) |
| text-muted | #706E6D (500) | #AFACAB (400) |
| text-disabled | #AFACAB (400) | #444342 (600) |
| text-primary | #3F5DB3 (blue-600) | #6C94EC (blue-300) |
| text-success | #0E6245 (green-500) | #1EA672 (green-300) |
| text-warning | #983705 (yellow-500) | #D97917 (yellow-300) |
| text-danger | #940821 (red-600) | #E46C63 (red-300) |
| outline-focus | #ADC7FC (blue-100) | #324994 (blue-700) |

Primary fill is blue-500 #4B70CC. The connected dot is green-300 #1EA672 (device web page). The gray ramp runs 0 to 1100 (#111010). Android mirrors the palette by hand, with step names in comments.

## Type, shape and density

- Inter variable, self-hosted; system mono stack (SFMono, Consolas, Menlo).
- Console body: 14 px, line height 1.43, tracking -0.015em. Common sizes 12, 13, 14, 16, 18, 20, 24 px. Weights 400 to 700.
- Radius tokens: 2, 4, 6, 8, 12, 16 px. Buttons, inputs, tooltips and menus use 6 px; dialogs 8 px; status badges are pills.
- Spacing step 4 px. Input height 36 px (the older device page: 38 px).
- Shadows: named per use (button, form, soft, popover, dialog, tooltip). Dark roughly triples the alpha on the general steps and gives popover and tooltip a 1 px grey-700 ring. Dialogs gain a border.
- Android: title 18 sp, body 16 sp.

## Motion

- Buttons 120 ms; default 150 ms with `cubic-bezier(.4,0,.2,1)`.
- Popovers scale from 0.94 and fade, 120 ms, `cubic-bezier(.16,1,.3,1)`.
- Drawer slides 200 ms, `cubic-bezier(.2,0,0,1)`.
- Spinner 700 ms; three loading dots 1.4 s.
- Reduced motion covers some animations, such as the drawer; not all.

## Components

Console bundle names include table, badge, tooltip, dialog, dropdown menu, selects, tabs, step nav and toaster. The open device page has 14 primitives, including button, card, empty state, popover, quick copy, search input and toggle.

- Button: two variants (filled, minimal), five intents (base, primary, warning, danger, black), loading keeps width.
- Badge: `status` (pill) and `tag` (small radius). Light uses pale fill and dark text; dark switches to solid or half-opacity fills with no border.
- Machines page: free text plus typed filters (`lastseen:>3h`, `property:tailscale-ssh`), removable filter chips, filter state held in the URL.
- Phones: on iPhone Duo, one column folded, two columns unfolded.

## What makes it recognisable

Warm greys against one periwinkle accent, and machine facts that are made to be copied.

## Worth taking

1. **Typed filters in the search box, stored in the URL.** For the ruled table: accept `lastseen:>3h`-style terms alongside free text, show each as a removable chip, and make a saved view just a link (or a stored query string on desktop).
2. **An address copy card.** Replace bare hostnames and IPs with one control that shows the short form and offers every form to copy, used in rows, detail panes and session headers.
3. **Text roles separate from fill steps.** Give success, warning and danger their own `--color-text-*` value per theme (dark steps lighter), rather than reusing the dot or fill colour.
4. **Theme switch hygiene.** Pre-paint script, dark background in the HTML, `color-scheme` meta, no transitions while toggling.
5. **Elevation in dark by border, not shadow.** Give popovers, toasts and dialogs a 1 px ring token that exists only in dark.

## Avoid

- Disabled states by opacity: their own post calls it a compromise that depends on the background.
- Hand-copied palettes per platform. Android's dark scheme keeps pale light-theme container colours, and the post reports console/mobile drift. Generate from one token file.
- Removing focus outlines globally and restoring them per component.

## Licence

`tailscale/tailscale` and `tailscale-android` are BSD-3-Clause: code may be reused if the copyright notice and licence text are kept, and their names are not used to endorse. The console CSS and the macOS, iOS and Windows GUIs have no open licence found: learn from them, do not copy. BSD does not grant the Tailscale name or logo.

## Not found

- A public design-system site or component library (`tailscale/tailscale-ui-components` returned 404 through the API).
- Source, tokens or metrics for the macOS, iOS and Windows apps.
- Console table row height, and phone-width console behaviour (needs sign-in).

## Sources

- https://console.tailscale.com/admin/ (public HTML shell, `/admin/assets/index-T7vBxUJH.css`, component chunks)
- https://tailscale.com/blog/heart-of-dark-mode (2024-08-29)
- https://github.com/tailscale/tailscale/tree/main/client/web (`src/index.css`, `tailwind.config.js`, `styles.json`, `src/ui/`)
- https://github.com/tailscale/tailscale-android/blob/main/android/src/main/java/com/tailscale/ipn/ui/theme/Theme.kt
- https://tailscale.com/docs/features/access-control/device-management/how-to/filter
- https://tailscale.com/blog/windowed-macos-ui-beta (2025-09-26)
- https://tailscale.com/blog/windows-gui-features-1106 (dated 2026-12-07)
- https://tailscale.com/changelog
