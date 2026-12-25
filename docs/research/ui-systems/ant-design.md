# Ant Design

## What it is
A React component library and design system for enterprise web apps,. Current release: 6.7.4 (14 December 2026) [1]. Look: 14 px system font, white cards on pale grey, hairline borders, 6 px corners. Styles are CSS-in-JS; v6 uses CSS variables by default and needs React 18+ [2].

## Theming
Three token layers [3]:
- **Seed**: a few inputs (`colorPrimary`, `fontSize` 14, `borderRadius` 6, `controlHeight` 32, `sizeUnit` 4) [4].
- **Map**: scales computed from seeds by an "algorithm" function.
- **Alias**: role names used by components (`colorSplit`, `controlItemBgHover`) [5].

Components add their own tokens (`rowHoverBg`) [3].

`ConfigProvider` takes `theme={{ token, algorithm, components }}`. Built-in algorithms are default, dark and compact, and they combine (`[dark, compact]`). Themes switch at run time and nest, so regions can differ [3]. `zeroRuntime` swaps runtime styles for a static CSS file [3].

No high-contrast theme [6].

## Tokens
"Calc" means computed from the source formula. Sources [4][7][8][9].

| Role | Light | Dark |
|---|---|---|
| Primary | #1677ff | #1668dc |
| Success | #52c41a | #49aa19 |
| Warning | #faad14 | #d89614 |
| Error | #ff4d4f | generated; not found |
| Page `colorBgLayout` (calc) | #f5f5f5 | #000000 |
| Surface `colorBgContainer` (calc) | #ffffff | #141414 |
| Popup `colorBgElevated` (calc) | #ffffff | #1f1f1f |
| Border (calc) | #d9d9d9 | #424242 |
| Secondary border (calc) | #f0f0f0 | #303030 |
| Text | black 88% | white 85% |
| Text 2 / 3 / 4 | black 65 / 45 / 25% | white 65 / 45 / 25% |
| Fill 1 to 4 | black 15 / 6 / 4 / 2% | white 18 / 12 / 8 / 4% |
| Selected background | #e6f4ff | #15325b |

Dark makes higher surfaces lighter. Each status colour expands into background, border, hover and text steps [8].

## Type, shape and density
- Font: system stack; code in SFMono/Consolas/Menlo [4]. The guide asks for tabular figures in number columns and 3 to 5 sizes per product [10].
- Size/line (calc): 12/20, 14/22, 16/24, 20/28, 24/32, 30/38, 38/46; strong weight 600 [5][11].
- Radius: XS 2, SM 4, base 6, LG 8. A seed of 4 gives 1, 4, 4, 4 [12].
- Lines 1 px; focus 3 px (`lineWidth * 3`) [5].
- Control heights: 16, 24, 32, 40. Spacing: 4, 8, 12, 16, 20, 24, 32, 48 [13].
- Table cell padding (block/inline): large 16/16, medium 12/8, small 8/8; header #fafafa, hover the same faint fill [14]. Rows compute to about 55 and 39 px.
- Compact: font 12, control height 28, padding about halved [15].
- Shadows: three soft layers for popups; a lighter three-layer "tertiary" one [5].
- Breakpoints run from 480 to 1920 [5]. `ant-design-mobile` is a separate library (v5.43.0) [16].

## Motion
Durations 0.1, 0.2, 0.3 s; named easings, e.g. ease-in-out `cubic-bezier(0.645, 0.045, 0.355, 1)` [4]. `motion: false` sets all three durations to zero [5]. A shared helper removes transitions and animations under `prefers-reduced-motion: reduce` [17] (component coverage not checked).

## Components
74 component folders, not counting grid `row`/`col` and internals [18]. Notable: Table (sort, filter, fixed columns, expand, virtual), Tree, Splitter, Tabs, Drawer, Descriptions, Statistic, Segmented, Steps, Timeline, Tour, Result, Empty, Skeleton, FloatButton, Masonry, and Listy, a grouped virtual list added in 6.6 [19]. Written page patterns cover lists and detail pages [20].

## What makes it recognisable
Blue primary, pale blue selection, roomy pale-header tables, and the same 32 px control and 14/22 text everywhere.

## Worth taking
1. **Seed, map, role layers.** In plain CSS, keep about five seeds (accent, base, ink, radius, control height), derive ramps with `color-mix()`, and let components read only role names, so a theme sets only seeds.
2. **Density as its own switch.** Add `data-density="compact"` that changes only size and type properties, independent of light/dark. The control room needs no second stylesheet.
3. **Text and fill as alpha of one ink colour.** Four text levels and four fills work on any surface, so hover and selection need no per-panel values. Check contrast on the weakest text levels.
4. **Table rules.** Three paddings, no zebra, one hover fill, separate selected and selected-hover fills, `-` for empty cells, and time, status and action cells that never wrap [21]. Fits the quiet table.

## Avoid
- Copying the default contrast: the published design file itself says white on the primary blue and some selected-row text fall below WCAG AA [6].
- A 14-step preset rainbow, and large blurred shadows, which fight a one-accent ruled look.
- Trusting the design file over source: it says tables are square [6]; the tokens round the header [14].

## Licence
MIT [22]: copy or adapt freely, keeping the copyright and permission notice with substantial portions. Images, icons and name were not checked.

## Not found
Dark error hex (generated at run time); values measured in a running app; a high-contrast theme, forced-colors or `prefers-contrast` support (code search, possibly incomplete); phone touch-target guidance.

## Sources
Repository paths are under https://github.com/ant-design/ant-design/blob/6.7.4/

1. https://github.com/ant-design/ant-design/releases/tag/6.7.4
2. docs/react/migration-v6.en-US.md
3. docs/react/customize-theme.en-US.md
4. components/theme/themes/seed.ts
5. components/theme/util/alias.ts
6. https://ant.design/design.md
7. components/theme/themes/default/colors.ts and dark/colors.ts
8. components/theme/themes/shared/genColorMapToken.ts
9. https://unpkg.com/@ant-design/colors@8.0.1/lib/presets.js
10. docs/spec/font.en-US.md
11. components/theme/themes/shared/genFontSizes.ts
12. components/theme/themes/shared/genRadius.ts
13. components/theme/themes/shared/genControlHeight.ts and genSizeMapToken.ts
14. components/table/style/index.ts
15. components/theme/themes/compact/
16. https://github.com/ant-design/ant-design-mobile/releases/tag/v5.43.0
17. components/style/motion/util.ts
18. https://github.com/ant-design/ant-design/tree/6.7.4/components
19. components/listy/index.en-US.md
20. https://github.com/ant-design/ant-design/tree/6.7.4/docs/spec
21. docs/spec/data-display.en-US.md
22. LICENSE
