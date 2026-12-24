# Coolify: theming and design system

Checked 2026-12-23. Stable: v4.7.13 (2026-12-19). `DESIGN.md` matches that tag; other source is from `main`.

## What it is

A self-hosted platform that deploys apps, databases and services to your own servers over SSH. The web UI is Laravel 12, Livewire 3, Blade, Alpine and Tailwind CSS 4.3.5, with Svelte 5 for its node-canvas views. `DESIGN.md` documents a portable design language and Coolify's implementation of it. It looks compact and neutral, with a purple accent, nested cards and raised buttons.

## Theming

- Tokens are CSS custom properties in `resources/css/app.css` (Tailwind `@theme`, then `.dark` and `html:not(.dark)` overrides).
- Modes: Light, System, Dark (the default) and Custom.
- Custom takes four colours (sidebar, selected, accent, background). CSS `color-mix` derives the surface, border and text ladder; script picks readable text colours. It has named presets and a share code. The sidebar can be dark while the page is light.
- Separate switches: UI scale 80/90/100% (root font size), page width, navigation default/floating, style 3D/flat, chart times.
- Terminals have their own theme picker, including "system".
- I found no high-contrast theme or `prefers-contrast`/`forced-colors` rule in `app.css`.

## Tokens

| Role (app.css) | Light | Dark |
|---|---|---|
| Canvas | `oklch(97% 0 0)` | `oklch(14.48% 0 0)` |
| Elevated | `oklch(98% 0 0)` | `oklch(20.02% 0 0)` |
| Base | `oklch(100% 0 0)` | `oklch(22.64% 0 0)` |
| Recessed | `oklch(96% 0 0)` | `oklch(25.2% 0 0)` |
| Fill | `oklch(92.2% 0 0)` | `oklch(29.31% 0 0)` |
| Line | `oklch(14.5% 0 0 / 0.1)` | `oklch(36% 0 0)` |
| Divider | `oklch(0% 0 0 / 0.04)` | `oklch(100% 0 0 / 0.045)` |
| Muted text | `oklch(50% 0 0)` | faint `oklch(65% 0 0)`, subtle `oklch(70.8% 0 0)` |
| Brand (hover, press, depth) | `#6b16ed` (`#7317ff`, `#5a12c7`, `#4a0fa3`) | same |
| Success | `oklch(48% 0.135 149.58)` | `oklch(72.27% 0.192 149.58)` |
| Warning | `oklch(50% 0.105 80)` | `oklch(88.13% 0.1507 91.7)` |
| Error | `oklch(52% 0.2 27.33)` | `oklch(66% 0.2 27.33)` |
| Card / sidebar | see Canvas | `#121212` / `#120e1a` |

Greys have zero chroma. CSS comments record contrast reasons for muted-text and status values. `DESIGN.md` gives the light canvas as 98.5%, while `app.css` has 97%.

## Type, shape and density

- Geist Sans (Inter fallback) and Geist Mono.
- Sizes: 11px meta and section labels, 12px badges, 13px navigation, buttons and cells, 14px inputs, 24px page titles. Weights 500 and 600.
- Heights: badge 24, controls 32, navigation row 36, table header 40, table row 48px. Top bar 48px; sidebar 224px, or 64px collapsed.
- Radius: 6px menu options, 8px inputs and wells, 10px menus, 12px cards, full pills. Buttons are 6px in the component CSS but 8px in the scale table.
- Card padding 6px, well 16px, gaps 24px.
- Below 1024px the sidebar becomes a drawer under a sticky header of about 56px. Below 600px, domain tables become summary cards with 40px icon targets.

## Motion

80ms button lift and press; 120ms colour and focus; 150ms menus and row hover; 180ms disclosure. Ease-out is `cubic-bezier(0.23, 1, 0.32, 1)`; drawer easing `cubic-bezier(0.32, 0.72, 0, 1)`. Buttons rise 1px on hover and sink 2px on press; flat style uses `scale(0.97)`. Reduced motion is handled piecemeal: media queries for the drawer, settings navigation and submenu swaps, plus `motion-safe`/`motion-reduce` utilities. Global coverage not verified.

## Components

145 Blade component files and 22 canvas Svelte files. Notable: layer card (outer box, title row, inset well), listbox replacing native select, data table with toolbar and pagination, status badge, split action, command palette, unsaved-changes bar, confirmation modal, toast, skeletons, terminal theme selector, environment and deploy canvases.

## What makes it recognisable

- The card-and-well: a tinted outer box holding the title, with an inset panel for content.
- Tactile controls: a 2px bottom edge on buttons and sidebar icon tiles, on a purple-black sidebar in default dark.

## Worth taking

1. **Bare status badge:** 6px dot plus plain text, only the dot coloured, a ping (motion-safe) while in progress, a spinner for running jobs. Use it in every machine and agent row instead of pills; it suits the quiet table.
2. **Derived themes:** derive surfaces with `color-mix` from background, text, light flag and accent, so extra themes are cheap. Check contrast.
3. **Status colours per mode:** darken them in light mode, keep warning distinct from the accent, and record contrast ratios beside the tokens.
4. **Unsaved bar:** one bottom-centre Reset/Save bar per form, stacked on phones, replacing per-section save buttons in hosting settings.
5. **Table rules:** drop secondary columns before scrolling sideways, hide one-page pagination, omit summaries that repeat the table. On phones, use summary rows with 40px actions.
6. **Terminal picker:** before a session exists, show a filterable list of machines and containers, not an empty black canvas.

## Avoid

- Card-in-card everywhere: it costs height and fights a dense or ruled layout.
- Lifting buttons and tiles: they needed a flat opt-out and clash with 2 and 4px corners.
- Unchecked design docs: besides the mismatches above, one section calls the status badge a pill and another says bare.

## Licence

Apache 2.0. Copied or adapted code needs the licence text, retained notices and marked changes. No trademark rights: do not reuse the name or logo. Font licences not checked.

## Not found

- A public design site or component gallery (only the repository and coolify.io checked).
- High-contrast mode.
- A row-density setting other than UI scale.
- Hex equivalents for the oklch values (not converted).
- Rendered check: the app was not run. No values come from coolify.io.

## Sources

- https://coolify.io/
- https://github.com/coollabsio/coolify
- https://github.com/coollabsio/coolify/releases/tag/v4.7.13
- https://github.com/coollabsio/coolify/blob/main/DESIGN.md
- https://github.com/coollabsio/coolify/blob/main/resources/css/app.css
- https://github.com/coollabsio/coolify/blob/main/package.json
- https://github.com/coollabsio/coolify/blob/main/composer.json
- https://github.com/coollabsio/coolify/blob/main/resources/views/layouts/base.blade.php
- https://github.com/coollabsio/coolify/blob/main/resources/views/components/theme-controls.blade.php
- https://github.com/coollabsio/coolify/blob/main/resources/views/components/status-badge.blade.php
- https://github.com/coollabsio/coolify/blob/main/LICENSE
