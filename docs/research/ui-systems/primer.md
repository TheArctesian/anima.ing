# GitHub Primer

## What it is

GitHub's design system: tokens, React and Rails components, and the older `primer/css`, now in maintenance only. It looks quiet and compact: cool greys, 1px borders, 14px body text, blue links, green primary buttons. Versions read on 2026-12-23: primitives 11.10.1 (2026-12-07), React 38.50.0 (2026-12-16). React uses CSS Modules over custom properties.

## Theming

- Three layers: base scales, functional (role) tokens, component tokens. Base colour scales have 14 steps (0 to 13); dark scales are inverted.
- Tokens are JSON5. `$value` is the light default; other themes override it inside `$extensions['org.primer.overrides']`.
- Output is one CSS file per theme, selected by `data-color-mode` (light, dark, auto) with `data-light-theme` and `data-dark-theme`. The day and night themes are chosen separately.
- React `ThemeProvider` takes `colorMode` (day, night, auto), `dayScheme`, `nightScheme`.
- 11.10.1 ships 14 theme files: light and dark, each in default, high contrast, colorblind, tritanopia and the two combinations with high contrast, plus dark dimmed and its high contrast. No user-defined theme editor was found.
- High contrast aims at 7:1 for most text.

## Tokens

| Token | Light | Dark |
|---|---|---|
| bgColor-default | #ffffff | #0d1117 |
| bgColor-muted | #f6f8fa | #151b23 |
| bgColor-inset | = muted | #010409 |
| fgColor-default | #1f2328 | #f0f6fc |
| fgColor-muted | #59636e | #9198a1 |
| borderColor-default | #d1d9e0 | #3d444d |
| borderColor-muted | #d1d9e0b3 | #3d444db3 |
| fgColor-accent | #0969da | #4493f8 |
| bgColor-accent-emphasis | #0969da | #1f6feb |
| fgColor-success / emphasis bg | #1a7f37 / #1f883d | #3fb950 / #238636 |
| fgColor-attention / emphasis bg | #9a6700 / #9a6700 | #d29922 / #9e6a03 |
| fgColor-danger / emphasis bg | #d1242f / #cf222e | #f85149 / #da3633 |
| fgColor-done | #8250df | #ab7df8 |

High contrast: light text #010409, border #454c54; dark text #ffffff, border #b7bdc8; muted border becomes the default border. Dark dimmed page is #212830. Light colorblind turns success into blue #0969da and danger into orange #bc4c00.

Roles also cover open, closed and sponsors. Each has `muted` and `emphasis` backgrounds; emphasis pairs only with `fgColor-onEmphasis`.

## Type, shape and density

- Sans: `Mona Sans VF`, then system fonts. Mono: `ui-monospace`, SF Mono, Menlo, Consolas.
- Sizes: 12, 14, 16, 20, 32, 40px. Weights: 300, 400, 500, 600. Body is 14px; titles are semibold.
- Radius: 3, 6 (default), 12, pill. Borders: 1, 2, 4px.
- Focus: 2px accent outline, offset -2px (inside the element).
- Resting shadow (light): `0 1px 1px 0 #1f23280a, 0 1px 2px 0 #1f232808`. Floating layers add a 1px ring to a soft drop shadow.
- Control heights: 24, 28, 32 (default), 40, 48px. Spacing: 2, 4, 8, 12, 16, 24px.
- Coarse pointer: minimum target 44px (fine: 16px); gaps between stacked controls grow from 8px to 12 or 16px.
- DataTable: 12px text on 20px lines; cell padding condensed 4/8, normal 8/12, spacious 12/16px. Computed normal row is about 37px with border.
- Narrow screens: dialogs can be bottom or full screen; page header parts hide per viewport range. For tables, the advice is set column widths, drop columns or scroll sideways.

## Motion

- Durations by role: micro 100, short 200, medium 300, long 500ms.
- Transitions: hover 100ms `ease`; state change 200ms `(0.6,0,0.2,1)`; enter 300ms `(0.3,0.8,0.6,1)`; exit 200ms `(0.7,0.1,0.75,0.9)`.
- Rules: UI motion at most 300ms, never over 500ms, no decorative motion, respect reduced motion. Overlay entry animates only under `prefers-reduced-motion: no-preference`.
- Dialog hard-codes its own 200ms curve.

## Components

The index lists 62. Notable: DataTable, ActionList (the base of menus and lists), PageLayout, SplitPageLayout, PageHeader, TreeView, UnderlineNav, SegmentedControl, Banner, InlineMessage, Blankslate (empty state), StateLabel, CounterLabel, KeybindingHint, RelativeTime, Truncate, Skeletons, Timeline.

Messaging: banners sit at the top of the page or section they concern; inline messages sit beside the field or action. System banners stay until resolved unless purely informative. Success messages are used sparingly. Toasts are not recommended.

## What makes it recognisable

- Flat bordered boxes and ruled tables on white or near-black, with shadow mostly reserved for floating layers.
- A colour grammar: blue for links and focus, green for the primary action, purple for "done".

## Worth taking

1. **Two strengths for each status.** Give each status a foreground, a tinted `muted` background and a solid `emphasis` background with one `onEmphasis` text colour. In the app, rows and tags stay tinted; only the one item needing attention gets the solid fill.
2. **Per-token theme overrides.** Keep one definition per role with light as default and overrides for dark and high contrast. A high-contrast theme then costs a few lines in plain CSS; muted borders collapse to full borders there.
3. **Pointer-driven density.** Under `@media (pointer: coarse)` change only minimum target and control gap. Desktop keeps 28/32px controls while phones get 44px targets, without a second stylesheet.
4. **Table density as one attribute.** A `data-cell-padding` attribute setting two variables serves both a ruled table and a dense control room.
5. **Placement rules for alerts.** Fleet-wide problems get one persistent banner; session or field errors stay inline; no toasts.

## Avoid

- Three radii up to 12px: the app's 2 and 4px are tighter.
- Green primary buttons beside a blue-green accent would blur "action", "accent" and "healthy".
- The full 14-theme and component-token matrix, which is too much to maintain for one app.

## Licence

`primer/primitives` and `@primer/react` are MIT: values and code may be copied or adapted if the copyright and licence notice go with substantial portions. MIT does not grant rights to GitHub's name or logos.

## Not found

- Live github.com values (not inspected).
- A documented fixed row height.
- Density and padding guidance on the DataTable page (truncated on fetch).
- Licence terms for Mona Sans and Octicons (not checked).

## Sources

- https://primer.style/product/ (pages `getting-started/foundations/color-usage`, `getting-started/react/theming`, `components`, `components/data-table/guidelines`, `ui-patterns/notification-messaging`)
- https://github.com/primer/primitives (`DESIGN_TOKENS_GUIDE.md`, `src/tokens/`, `contributor-docs/`)
- https://unpkg.com/@primer/primitives@11.10.1/dist/css/
- https://github.com/primer/react and https://github.com/primer/css
