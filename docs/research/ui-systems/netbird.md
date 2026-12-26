# NetBird dashboard

## What it is

The open-source web console for NetBird's private network: peers, access policies, routing, DNS, activity, and browser SSH, VNC and RDP sessions. Read at `main`; latest release [v2.103.1](https://github.com/netbirdio/dashboard/releases/tag/v2.103.1) (18 December 2026). Stack (`package.json`): Next.js 16, React 19, Tailwind 4, Radix primitives, shadcn configuration, class-variance-authority, TanStack Table, xterm, noVNC.

## Theming

- Light, Dark and System. Dark is the default. A `.dark` class and `color-scheme` sit on `<html>`; the choice is stored in `localStorage` (`netbird-theme`).
- Light arrived in v2.98.0 (19 November 2026). The toggle in the profile menu is still marked "Beta".
- The method: one grey ramp, `nb-gray-*`, held as space-separated RGB channels. `:root` redefines every stop for light, so the numbers invert: high stops are surfaces and low stops are text. Existing classes then follow the theme.
- The inversion was not enough alone. The [light mode PR](https://github.com/netbirdio/dashboard/pull/658) also swept hard-coded colours, dividers, badges, toasts and toggles, and aimed to leave dark unchanged.
- A pre-paint script prevents a flash; switching disables transitions briefly.
- No high-contrast or user-defined themes were found.

## Tokens

| Token | Light | Dark |
|---|---|---|
| `--nb-gray-DEFAULT` (app background) | 250 250 250 | 24 26 29 |
| `--nb-gray-960` | 255 255 255 | 22 24 27 |
| `--nb-gray-940` | 250 250 250 | 28 30 33 |
| `--nb-gray-900` | 238 238 238 | 46 50 56 |
| `--nb-gray-700` | 209 209 209 | 71 78 87 |
| `--nb-gray-500` | 135 135 135 | 97 110 121 |
| `--nb-gray-300` | 77 77 77 | 163 173 181 |
| `--nb-gray-100` | 33 33 33 | 228 231 233 |
| `--skeleton-base` / `-highlight` | 238 / 247 (grey) | 37 40 45 / 51 55 62 |
| Terminal background / foreground | #ffffff / #1a1a1a | #181a1d / #e4e7e9 |

Light is neutral; dark is cool blue-grey. Accent `--color-netbird` is #f68330, with `netbird-500` #f46d1b, in both themes. A second `nb-blue` scale centres on #31e4f5. Status uses green, red, yellow and sky scales; green-400 is #31c48d and red-500 #f05252. All are in [`globals.css`](https://github.com/netbirdio/dashboard/blob/main/src/app/globals.css).

## Type, shape and density

- Inter, self-hosted. The terminal uses Monaco, Menlo, "Ubuntu Mono" at 13px.
- Added sizes: `text-xsm` 0.8125rem (sidebar), `text-smd` 0.9375rem.
- Buttons and badges use `rounded-md`, sidebar items `rounded-lg`. `--radius-sm` is 0.125rem.
- Buttons use `py-2.5 px-4`; header skeletons are 42px high.
- Tables: 48px uppercase header row, cells `px-4 py-3`, skeleton rows 55px, 1px row rules and no side borders.
- Header 61px; sidebar 14rem, or 60px collapsed, expanding over content on hover.
- Below the `md` breakpoint the sidebar is hidden and the header shows a menu button. Page padding steps 16, 24, 32px.

## Motion

Collapsible sections open in 200ms with `cubic-bezier(0.22, 1, 0.36, 1)` and close in 150ms with `cubic-bezier(0.65, 0, 0.35, 1)`. Accordions take 0.2s; the overlay inset 300ms. Policy edges on the canvas have animated dashes, and new nodes pulse. `globals.css` has no `prefers-reduced-motion` rule.

## Components

About 150 non-test, non-story `.tsx` files under `src/components`; helpers included. Notable:

- `DataTable`: global search, filter chips, column settings, expandable rows, saved page size and filters.
- `ActiveInactiveRow`: status dot beside a name, with a second line.
- Selectors for peers, groups, ports and users; `Modal`, which stays usable beside the assistant panel; skeletons for each page type.
- `VNCToolbar`: a draggable tab at the top of the session that opens on hover or focus, holding Ctrl+Alt+Del, paste, cursor and disconnect. View-only and unauthenticated-server warnings are on it in amber.

A Storybook [visual regression script](https://github.com/netbirdio/dashboard/tree/main/.storybook/visual-regression) compares screenshots with the merge base.

## What makes it recognisable

Orange on near-black blue-grey, and roomy ruled tables with uppercase headers. Its Control Center adds a node graph of access.

## Worth taking

1. **Screenshot diffs per theme.** Render fixture states in light and dark and diff against the merge base, instead of checking by eye.
2. **Freeze transitions while switching theme.** Add `transition: none` for one frame around the token swap.
3. **Theme embedded surfaces too.** Recolour a live terminal from the app theme without recreating the session.
4. **A tucked session toolbar.** For VNC and RDP, a small top tab that expands on hover or focus gives the remote screen the whole window. Keep permission warnings visible when closed; touch needs tap to open.
5. **Folding the Status column into the name.** A dot, name and quiet second line, with an icon only when something is wrong, suits the quiet table and the one-thing page. Add a text or shape cue. [v2.39 notes](https://netbird.io/knowledge-hub/dashboard-simplified-layout) also describe removable filter chips and row actions in a menu.

## Avoid

- Inverting ramp numbers: it left near-black dividers in light mode.
- Status shown by an 8px green or grey dot alone, as `CircleIcon` does.
- Element colour rules such as `p:is(.dark *)` that beat ordinary utility classes, kept here for compatibility.

## Licence

The repository is [AGPL-3.0](https://github.com/netbirdio/dashboard/blob/main/LICENSE). Copying or adapting its code into a product can require releasing that product's source under AGPL, including for network use. Take ideas and write them fresh. Inter is shipped with an OFL text.

## Not found

- A published design system, contrast targets or high-contrast theme.
- Phone layouts for tables and remote sessions: not inspected.
- Computed heights: source classes only; nothing was run.
- No screenshots viewed.

## Sources

- https://github.com/netbirdio/dashboard (`package.json`, `src/`)
- https://github.com/netbirdio/dashboard/releases/tag/v2.98.0
- https://github.com/netbirdio/dashboard/pull/658
- https://netbird.io/knowledge-hub/dashboard-simplified-layout (11 June 2026)
- https://netbird.io/knowledge-hub/dashboard-sidebar-redesign (11 November 2026, v2.97)
