# Mantine

## What it is

A React component library. Current release 9.9.1, 10 December 2026 [1]; needs React 19.2+ [2]. Stock look: system fonts, blue accent, neutral greys, white or charcoal pages, 8 px corners, roomy controls [3][4].

## Theming

- One JavaScript theme object, merged over defaults by `MantineProvider`, becomes `--mantine-*` CSS variables [3][5]. A `cssVariablesResolver` adds or overrides them in three groups: shared, light, dark [6].
- Layers: 10-step ramps, then per-colour roles (`filled`, `filled-hover`, `light`, `light-hover`, `light-color`, `outline`, `text`), then `--mantine-primary-color-*` aliases [5][7].
- Scheme is `light`, `dark` or `auto` (default `light`), set as `data-mantine-color-scheme` on `<html>`, saved in local storage, with a pre-hydration script against flashes [8].
- A "virtual colour" names one hue for light and another for dark [9].
- No high-contrast theme found. `autoContrast` (off) picks black or white text on filled colour [3].
- Styling: CSS modules with named inner parts, static `.mantine-Button-root` classes and per-part variables [10]. Optional `styles.layer.css` wraps everything in `@layer mantine` [11].

## Tokens

| Role | Light | Dark |
|---|---|---|
| Page | `#fff` | `#242424` (dark-7) |
| Text | `#000` | `#C9C9C9` (dark-0) |
| Dimmed text | `#868e96` | `#828282` |
| Raised control | `#fff` | `#2e2e2e` |
| Control hover | `#f8f9fa` | `#3b3b3b` |
| Control border | `#ced4da` | `#424242` |
| Table/shell border | `#dee2e6` | `#424242` |
| Row hover | `#f1f3f5` | `#3b3b3b` |
| Accent filled | `#228be6` (blue-6) | `#1971c2` (blue-8) |
| Accent link | `#228be6` | `#4dabf7` |
| Tinted fill (blue) | `#d0ebff` | `rgba(12,50,86,1)` |
| Text on tint | `#1864ab` | `#e7f5ff` |
| Error | `#fa5252` | `#e03131` |
| Success | `#099268` | `#099268` |

Sources [4][5][12][13]. Neutral ramps: `gray` `#f8f9fa`...`#212529` (cool) for light; `dark` `#C9C9C9`...`#141414` (pure grey) for dark [4].

## Type, shape and density

- System UI and system mono stacks. Body 16/1.55; sizes 12, 14, 16, 18, 20; headings 34, 26, 22, 18, 16, 14 at 700. Weights 400, 600, 700 [3][14].
- Radius 2, 4, 8, 16, 32; default `md` = 8 [3].
- Spacing 10, 12, 16, 20, 32. Breakpoints 36, 48, 62, 75, 88 em [3].
- Five shadows, soft layered black at 4-10%. Popovers are a 1 px border with no shadow by default; modals use `xl` [3][15][16].
- Heights xs-xl: buttons and inputs 30, 36, 42, 50, 60 (default 36); compact buttons 22-40; icon buttons 18, 22, 28, 34, 44; badges 16-32 [17][18].
- Tables: 14 px text, 7 px vertical and 10 px horizontal padding, so about 37 px per row (my arithmetic). Row rules on; hover, stripes, sticky head and tabular figures are opt-in [12][19].
- Focus: 2 px accent outline, 2 px offset, keyboard only. Press: 1 px downward nudge [20].

## Motion

Tooltip fade 100 ms; popover fade 150 ms; modal fade-down 200 ms; collapse and app shell 200 ms; generic `Transition` 250 ms `ease` [21][22]. Button loading slides the label out over 150 ms [17]. `respectReducedMotion` defaults to **false** [3].

## Components

128 folders in core [23], plus packages for dates, schedule, charts, forms, notifications, spotlight, rich text and more [24]. Relevant here: `AppShell`, `Splitter`, `Table`, `Tree`, `DataList`, `Stat`, `EmptyState`, `Kbd`, `Menubar`, `Toolbar`, `FloatingWindow`. `Splitter` has a 2 px line, grip, keyboard steps (1%, Shift 10%) and double-click reset [25]. Version 9.0 (31 March 2026) added several, raised default radius to `md`, medium weight to 600, and made tinted fills opaque [26].

## What makes it recognisable

The variant-by-colour grid (filled, light, outline and so on, for any ramp) and uppercase bold pill badges with a `dot` variant [5][18].

## Worth taking

1. **Role set per status colour.** Define `filled`, `tint`, `tint-hover`, `on-tint`, `outline` once per hue (accent, ok, warn, fail), with separate light and dark recipes [7]. Components then take a hue, and status chips stop needing their own colours.
2. **Opaque dark tints.** Precompute solid tinted fills, so a highlighted row or "needs attention" band looks the same on any surface [13][26].
3. **Splitter behaviour** for the multi-pane direction: keyboard resize with a large Shift step, double-click restores the two neighbours, collapsible panes, no transition while dragging [25][27].
4. **Sticky header rule.** With `border-collapse`, borders drop from sticky cells; redraw with an inset `box-shadow` [12]. Fixes ruled tables directly.
5. **Dot badge for machine state:** neutral chip, coloured dot, text label [18]. Keeps a ruled fleet table calm.

## Avoid

- Its dimmed text: about 3.3:1 on white and 4.0:1 on dark (my calculation from [4][5]), below 4.5:1.
- 8 px radius, 16 px body and 36 px controls: too soft and loose for a dense 2/4 px app.
- Reduced motion off by default, and a cool light ramp paired with a neutral dark one.

## Licence

MIT, copyright Vitaly Rtishchev [28]. Values and code may be copied; keep the copyright and permission notice with any substantial portion.

## Not found

High-contrast theme; phone-specific control heights or row heights (none seen in the files read); a Figma kit or written design principles (not looked for); Svelte port status (not checked).

## Sources

GH = https://github.com/mantinedev/mantine/blob/master ; C = GH/packages/@mantine/core/src ; P = C/core/MantineProvider

1. https://github.com/mantinedev/mantine/releases/tag/9.9.1
2. GH/packages/@mantine/core/package.json
3. P/default-theme.ts
4. P/default-colors.ts
5. P/MantineCssVariables/default-css-variables-resolver.ts
6. https://mantine.dev/styles/css-variables/
7. P/MantineCssVariables/get-css-color-variables.ts
8. https://mantine.dev/theming/color-schemes/
9. P/MantineCssVariables/virtual-color/virtual-color.ts
10. https://mantine.dev/styles/styles-api/
11. https://mantine.dev/styles/mantine-styles/
12. C/components/Table/Table.module.css
13. P/default-css-variables.css
14. P/baseline.css
15. C/components/Popover/Popover.module.css
16. C/components/ModalBase/ModalBase.module.css
17. C/components/Button/Button.module.css (also Input, ActionIcon)
18. C/components/Badge/Badge.module.css
19. C/components/Table/Table.tsx
20. P/global.css
21. C/components/Transition/Transition.tsx
22. C/components/Tooltip/Tooltip.tsx (also Popover, Modal, Collapse, AppShell)
23. https://github.com/mantinedev/mantine/tree/master/packages/@mantine/core/src/components
24. https://github.com/mantinedev/mantine/tree/master/packages/@mantine
25. C/components/Splitter/Splitter.tsx
26. https://mantine.dev/changelog/9-0-0/
27. C/components/AppShell/AppShell.module.css
28. GH/LICENSE
