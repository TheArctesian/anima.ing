# Komodo

## What it is

A web app for building and deploying software on many servers: stacks, containers, builds, procedures, alerts and browser terminals. Current release v2.4.0, 2026-12-11. The UI is React 19 on Mantine 9, styled with a Mantine theme object plus SCSS. Its theme and shared components live in a separate library, `mogh_ui` (7.1.2). Values below come from the `main` branches, which may be ahead of that release.

## Theming

- Light, dark and auto; auto is the default. A top-bar menu picks one.
- Each mode is set by one body colour. Surfaces (`accent`) and borders (`accent-border`) are ten-step ramps generated from it with Mantine's `darken` and `lighten`, wrapped as "virtual colors" that swap with the mode.
- Status colours are named by intent: Good, Neutral, Warning, Critical, Unknown (None has no colour). One function per resource type maps its state to an intent.
- The primary colour is a prop, defaulting to the neutral surface ramp, so there is no brand accent in ordinary controls.
- Users cannot make themes, and no high-contrast mode turned up. Admins colour tags from a fixed set of hues.
- The terminal has its own two hard-coded palettes, and the code editor its own themes.

## Tokens

| Token | Light | Dark |
|---|---|---|
| body | `#f8f9fa` | `#0f1115` |
| text | `#000000` | `#ffffff` |
| accent step 0, then each step | darken body .02, then .01 | lighten body .025, then .02 |
| accent-border step 0, then each step | darken body .10, then .01 | lighten body .08, then .03 |
| Good | `#22C55E` | same |
| Neutral | `#3B82F6` | same |
| Warning | `#EAB308` | same |
| Critical | `#EF0044` | same |
| Unknown | `#A855F7` | same |
| terminal background | `#EDEEEF` | `#15171B` |
| terminal selection | `#C8D9FA` | `#B4BFD6` |
| terminal scrollbar | `#D3D3D3` | `#232528` |

Borders are usually drawn at 40 to 50% strength and get stronger on hover.

## Type, shape and density

- No custom font: Mantine's system stack, sizes 12, 14, 16, 18, 20 px; headings 34, 26, 22 px. The terminal asks for plain `monospace`.
- Radius: Mantine's 4 px (`sm`) on controls, 8 px (`md`) on cards, tables, menus and badges.
- Spacing: 10, 12, 16, 20, 32 px.
- Mantine defaults: buttons and inputs 36 px high; table text 14 px with 7 px vertical cell padding.
- Shell: 62 px top bar, 240 px sidebar, generous page padding.
- Phone: the sidebar becomes a burger drawer, long tab rows become a select, and buttons and inputs go to 16 px text under 768 px to stop zoom.

## Motion

150 ms ease on border and background hovers. Dashboard-style "fancy" cards also lift 4% and gain a shadow. `scroll-behavior: smooth` is set on everything. Mantine's `respectReducedMotion` defaults to false and the theme does not turn it on; I found no reduced-motion handling.

## Components

Shared: Page, Section, EntityHeader, StatusBadge, StatBar, InfoCard, DataTable, ConfirmButton, ConfirmModal, mobile-friendly tabs, config editor with unsaved-changes handling, search picker, Monaco wrapper. Komodo adds log viewer, xterm terminal, tags, a command-palette search and dashboard summary cards with donut charts. Icons are Lucide.

## What makes it recognisable

- The entity header: a band tinted with the state colour, a 2rem icon in the same colour, then a large bold name.
- State as upper-case text pills on a faint tint of the same colour, over otherwise monochrome, rounded, bordered boxes.

## Worth taking

1. **Intent layer for status.** Each domain state maps to one of five intents, in one file, and only intents have colours. In our app: one mapping module for machine, session, application and agent states, including "update available" and "version mismatch" turning a healthy state into Warning.
2. **Unknown is not zero.** StatBar shows "N/A" and an empty bar when a machine is unreachable, and colours by per-machine warning and critical thresholds. Apply to every meter and table cell.
3. **Inline two-step confirm.** The button reads "Confirm" for 4 seconds, resets on blur and guards against double firing. Use it for restart and stop, in place of dialogs.
4. **Table behaviours.** Sticky header, sort order remembered per table, rows that open by Enter or Space, right-click menu. These suit the quiet ruled table direction.
5. **Tabs that collapse to a select**, with the breakpoint chosen by tab count. Use on the phone detail screens.

## Avoid

- One status hex for both modes, used as text on its own tint. By my calculation `#EAB308` on a near-white ground is about 2:1. Give each intent separate light and dark values.
- Breakpoints defined twice and disagreeing: the theme says `sm` is 48em, the SCSS and PostCSS say 54em.
- Neutral shown in blue. In our app blue-green is the accent, so "stopped" should be grey.
- Card lift on hover and smooth scroll everywhere, with no reduced-motion opt-out.

## Licence

Komodo is GPL-3.0 (the UI package says GPL-3.0-or-later). `mogh_ui` is MPL-2.0, a file-level copyleft. Take ideas and behaviour, and do not copy code from either unless those terms are acceptable.

## Not found

- Computed hex values for the surface and border ramps.
- Official screenshots, a design site or written design guidelines; I did not view the running UI.
- Exact rendered row height.

## Sources

- https://komo.do and https://komo.do/docs/intro
- https://github.com/moghtech/komodo/releases/tag/v2.4.0
- https://github.com/moghtech/komodo/blob/main/ui/package.json
- https://github.com/moghtech/komodo/blob/main/ui/src/lib/color.ts
- https://github.com/moghtech/komodo/blob/main/ui/src/app/index.tsx
- https://github.com/moghtech/komodo/blob/main/ui/src/components/terminal/xterm.tsx
- https://github.com/moghtech/komodo/blob/main/ui/postcss.config.cjs
- https://github.com/moghtech/lib/blob/main/ui/src/theme.tsx
- https://github.com/moghtech/lib/blob/main/ui/src/theme.scss
- https://github.com/moghtech/lib/blob/main/ui/src/index.scss
- https://github.com/moghtech/lib/blob/main/ui/src/color.ts
- https://github.com/moghtech/lib/tree/main/ui/src/components
- https://github.com/mantinedev/mantine/blob/master/packages/@mantine/core/src/core/MantineProvider/default-theme.ts
