# Radix (Primitives, Themes, Colors)

## What it is
MIT libraries from WorkOS. Primitives (`radix-ui` 1.9.1) are unstyled React parts that handle ARIA, focus and keyboard use. Themes (released 3.3.0, 2026-01-31; the changelog already lists 3.4.0) is a styled set built on them. Colors (3.0.0) is a set of 12-step scales. Look: neutral, rounded, translucent, one accent.

## Theming
- One `Theme` element takes `appearance` (inherit, light, dark), `accentColor` (26, default indigo), `grayColor` (auto, gray, mauve, slate, sage, olive, sand), `panelBackground` (default translucent), `radius` (none to full, default medium) and `scaling` (90 to 110%).
- Props become `data-*` attributes and classes; nested themes inherit.
- Layers: raw scale (`--teal-9`), then `--accent-1..12`, `--focus-1..12` and `--color-background`, `-panel`, `-surface`, `-overlay`.
- `auto` picks a tinted gray (teal gets sage).
- Dark mode is a `.dark` class; following the system is left to another library.
- I saw no high-contrast theme or `forced-colors` rules; `highContrast` is a per-component prop.

## Tokens
Step roles: 1-2 app backgrounds; 3 rest, 4 hover, 5 pressed or selected; 6 quiet separator, 7 control border, 8 strong border and focus ring; 9 solid, 10 solid hover; 11 secondary text, 12 main text. Only 11 and 12 have a contrast promise: APCA Lc 60 and Lc 90 on step 2 of the same scale.

| Token | Light | Dark |
|---|---|---|
| slate 1 / 2 | #fcfcfd / #f9f9fb | #111113 / #18191b |
| slate 3 / 4 / 5 | #f0f0f3 / #e8e8ec / #e0e1e6 | #212225 / #272a2d / #2e3135 |
| slate 6 / 7 / 8 | #d9d9e0 / #cdced6 / #b9bbc6 | #363a3f / #43484e / #5a6169 |
| slate 9 / 11 / 12 | #8b8d98 / #60646c / #1c2024 | #696e77 / #b0b4ba / #edeef0 |
| teal 3 / 8 / 9 | #e0f8f3 / #53b9ab / #12a594 | #0d2d2a / #207e73 / #12a594 |
| teal 11 / 12 | #008573 / #0d3d38 | #0bd8b6 / #adf0dd |
| red 9 / 11 | #e5484d / #ce2c31 | #e5484d / #ff9592 |
| green 9 / 11 | #30a46c / #218358 | #30a46c / #3dd68c |
| amber 9 / 11 | #ffc53d / #ab6400 | #ffc53d / #ffca16 |
| teal surface | #f0faf8cc | #13272580 |
| --color-background | white | gray 1 |
| --color-panel-solid | white | gray 2 |

Scales also have alpha and P3 versions. `--teal-contrast` is white; by my calculation white on teal 9 is about 3.1:1, below the 4.5:1 WCAG asks of small text.

## Type, shape and density
- System font stack; code in Menlo or Consolas. Sizes 12, 14, 16, 18, 20, 24, 28, 35, 60px; default 16/24. Weights 300, 400, 500, 700. Tracking tightens as size grows.
- Space 4, 8, 12, 16, 24, 32, 40, 48, 64px. Radius 3, 4, 6, 8, 12, 16px, times 0.75 (small) or 1.5 (large).
- Buttons 24, 32, 40, 48px. Menu items 24 or 32px. Table rows at least 36px (8px padding), 44px (12px), or 48px.
- Table rows are divided by an inset 1px `--gray-a5` shadow.
- Six shadow levels, built on 1px rings; translucent panels blur by 64px.
- No automatic phone density; size props can vary by breakpoint.

## Motion
- Dialog: in 200ms, out 100ms, `cubic-bezier(0.16, 1, 0.3, 1)`, with 5px rise and 0.97 scale; overlay 200ms in, 160ms out. These sit inside `prefers-reduced-motion: no-preference`.
- Switch: thumb 140ms; 30ms while pressed. Segmented control: 100ms slide, 80ms label cross-fade.
- Primitives expose `data-state="open|closed"` and hold the element in the page until a CSS exit animation ends.

## Components
- Primitives, about 30: accordion, dialogs, menus, menubar, navigation menu, popover, hover card, tooltip, select, form controls, one-time password and password fields, scroll area, tabs, toast, toolbar.
- Themes adds data list, table, segmented control, callout, skeleton, spinner, kbd, card variants of checkbox and radio, plus layout and type parts.
- Themes has no toast, combobox, command palette, tree or split pane.

## What makes it recognisable
The 12-step scale where a step number means a job, and alpha, hairline-ring surfaces that sit correctly on any background.

## Worth taking
1. **Give each grey and accent step one job.** Define `--grey-1..12` and `--accent-1..12` for both modes, then name by use (`--row-hover`, `--line`, `--control-border`, `--focus`, `--text-2`). Components then need few dark-mode rules.
2. **Alpha borders and fills.** Translucent dividers and hover fills let one token work on rows, panes and popovers.
3. **Check the solid accent separately.** Do not assume white on the blue-green passes: use a darker fill for text buttons, and keep the bright step for dots and tracks.
4. **Separate focus tokens** (`--focus-8`, 2px outline, 2px offset), so a red destructive control gets a red ring and accent changes carry through.
5. **Touch press halo.** Under `pointer: coarse`, give an active button a `0.5em` outline in `accent-a4`, visible around a fingertip.

## Avoid
- Blurred translucent panels over live terminals or remote screens (my judgement: repaint and legibility cost).
- 16px body text and 44px rows as the desktop default; a control room wants 12-14px and tighter rows.
- Hanging status on step 9 alone: amber needs dark text, and hues need a label or shape too.

## Licence
MIT for all three (Colors as marked on GitHub). Values and CSS may be copied; keep the copyright and permission notice with substantial portions.

## Not found
- A high-contrast or forced-colours mode.
- Text field heights (not checked).
- Any WCAG 2 ratio guarantee for the scales.
- One docs page gives focus rings both step 7 and step 8.

## Sources
- https://www.radix-ui.com/themes/docs/theme/color
- https://www.radix-ui.com/themes/docs/theme/dark-mode
- https://www.radix-ui.com/colors/docs/palette-composition/understanding-the-scale
- https://www.radix-ui.com/colors/docs/overview/aliasing
- https://www.radix-ui.com/primitives/docs/overview/releases (latest entry 2026-07-20)
- https://www.radix-ui.com/primitives/docs/guides/animation
- https://github.com/radix-ui/themes/tree/main/packages/radix-ui-themes/src (`styles/tokens`, `components`)
- https://github.com/radix-ui/colors/tree/main/src (`light.ts`, `dark.ts`)
- https://github.com/radix-ui/primitives/tree/main/packages/react
