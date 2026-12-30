# HeroUI

## What it is

An open-source component library (once NextUI) for React, with a separate React Native library. Version 3.2.9, dated 8 December 2026. React behaviour comes from React Aria Components; styling is Tailwind CSS v4 with BEM classes (`.button--primary`). Styles ship separately (`@heroui/styles`); React is optional for them, Tailwind is not. The look is soft and roomy: large radii, pill buttons, borderless fields, one blue accent.

## Theming

Themes are CSS custom properties; no provider. `variables.css` has shared primitives, then light and dark blocks selected by `.light`/`.dark` or `data-theme`. `theme.css` maps them to Tailwind names. Hover, soft, fill and border levels are computed with `color-mix()`.

A custom theme is a `[data-theme="name"]` block, with a second name for its dark form. A Theme Builder exports CSS. An opt-in `data-vibrant-palette` makes tinted text more saturated; the docs warn it may miss WCAG. No high-contrast theme is documented.

Theme variables switch on the class or attribute; the system scheme is left to the app.

## Tokens

| Token | Light | Dark |
|---|---|---|
| `--background` | `oklch(0.9702 0 0)` | `oklch(12% 0.005 285.823)` |
| `--foreground` | `oklch(0.2103 0.0059 285.89)` | `oklch(0.9911 0 0)` |
| `--surface` | white | `oklch(0.2103 0.0059 285.89)` |
| `--surface-secondary` | `oklch(0.9524 0.0013 286.37)` | `oklch(0.257 0.0037 286.14)` |
| `--muted` | `oklch(0.5517 0.0138 285.94)` | `oklch(70.5% 0.015 286.067)` |
| `--default` | `oklch(94% 0.001 286.375)` | `oklch(27.4% 0.006 286.033)` |
| `--border` | `oklch(90% 0.004 286.32)` | `oklch(28% 0.006 286.033)` |
| `--separator` | `oklch(92% 0.004 286.32)` | `oklch(25% 0.006 286.033)` |
| `--accent` (also `--focus`) | `oklch(0.6204 0.195 253.83)` | same |
| `--success` | `oklch(0.7329 0.1935 150.81)` | same |
| `--warning` | `oklch(0.7819 0.1585 72.33)` | `oklch(0.8203 0.1388 76.34)` |
| `--danger` | `oklch(0.6532 0.2328 25.74)` | `oklch(0.594 0.1967 24.63)` |
| `--fill` (foreground over transparent) | 4.5% | 9% |
| `--accent-soft` | 15% | 12% |
| `--backdrop` | black 50% | black 60% |

## Type, shape and density

**Type.** No typeface of its own: it inherits the app's font and uses Tailwind's scale. Buttons and table cells are 14px (`text-sm`); column headers 12px medium, muted. The design guide asks for sentence case, no decorative all-caps and tabular numbers for changing figures.

**Shape.** `--radius` is 8px and drives a scale of 2, 4, 6, 8, 12, 16, 24, 32px. Buttons use 24px, fields 12px, table corners are capped with `min(32px, …)`. Cards and fields are edged by shadow, not border: a 1px ring plus `0 1px 2px`. In dark the ring is white at 14%. Dark overlays get only an inset edge.

**Density.** Spacing step 4px. Heights are larger on phones than from `md` up: small 36/32px, medium 40/36, large 44/40. Inputs are 16px text on phones, 14px above. Table headers pad 16 x 10px, cells 16 x 12px (about 44px rows, my calculation). Controls under 24px can get a transparent 24px hit area (`touch-target`).

## Motion

Hover colour and shadow take 100ms ease-out; press scales to 0.97 over 250ms (0.98 small, 0.96 large). Popovers enter in 150ms from 90% scale with a 4px offset and exit in 100ms to 95%. Modal backdrops fade 150ms in, 100ms out. Toasts take 350ms in, 250ms out on `cubic-bezier(0.32, 0.72, 0, 1)`. Overlay keyframes avoid filters, which stalled on mid-range phones. Reduced motion follows the system setting, or `data-reduce-motion="true"` on any ancestor.

## Components

86 folders in the React package: forms, pickers (date, colour), overlays (modal, drawer, sheet, popover, toast), list box and menu, tabs, toolbar, meter, progress, skeleton, empty state, kbd, and a table with sorting, resizing, tree rows and virtualisation. Data Grid, AppLayout, Sidebar, KPI, File Tree, charts and agent pieces (approval card, tool call, chat) are in paid HeroUI Pro.

## What makes it recognisable

- Very round controls on flat, near-neutral surfaces separated by faint shadow rings.
- Variants named by intent (primary, secondary, tertiary, danger), with one primary per context.

## Worth taking

1. **One translucent `--fill`** (foreground at 4.5% light, 9% dark) for tab tracks, segmented controls and inset fields. One value then works on page and panel.
2. **Derived states.** Define accent, status colours and surfaces, then compute hover (90% colour, 10% its foreground) and tints (12 to 15%) with `color-mix()` in plain CSS. This shrinks the token file.
3. **In-app reduced motion**: a `data-reduce-motion` attribute alongside the media query, useful on a busy monitoring screen.
4. **Two heights per control size**, plus 16px inputs on phones (avoids iOS focus zoom), at your denser values.
5. **Table behaviour**: a focus ring drawn inset around the whole row; a 1px resize line with a 24px hit area that thickens to 2px accent; short header dividers instead of full column rules. Suits a ruled device table.

## Avoid

- The 24px pills, 12 to 32px container radii and 44px rows: too loose for a 2 and 4px, dense tool.
- `--fill`-style tints and `--border` as the only state or edge cue in dark: check contrast first. Field borders are zero-width by default.
- Trusting the guide over code: `DESIGN.md` says dark mode removes surface and field shadows, but 3.2.9 added rings there.

## Licence

The open-source repository is Apache-2.0: copying and changing is allowed if you keep the licence and notices and mark changed files. The easing curves are credited to another author in a comment. HeroUI Pro is a paid product with its own terms; do not copy from it.

## Not found

Default font, fixed row height, high-contrast theme, Pro's terms on copying and its price, native token values. No live demo was inspected.

## Sources

- https://github.com/heroui-inc/heroui/releases
- https://github.com/heroui-inc/heroui/blob/v3/packages/styles/themes/default/variables.css
- https://github.com/heroui-inc/heroui/blob/v3/packages/styles/themes/shared/theme.css
- https://github.com/heroui-inc/heroui/tree/v3/packages/styles/components
- https://github.com/heroui-inc/heroui/blob/v3/packages/styles/base/overlay-motion.css
- https://github.com/heroui-inc/heroui/blob/v3/packages/styles/variants/index.css
- https://github.com/heroui-inc/heroui/blob/v3/packages/styles/utilities/index.css
- https://github.com/heroui-inc/heroui/tree/v3/packages/react/src/components
- https://github.com/heroui-inc/heroui/blob/v3/LICENSE
- https://heroui.com/en/docs/react/getting-started/theming
- https://heroui.com/en/docs/react/getting-started/design-principles
- https://heroui.com/react/DESIGN.md
- https://heroui.com/en/docs/react/releases/v3-2-9
- https://heroui.com/native/llms.txt
- https://heroui.pro/docs/react/getting-started/licensing
