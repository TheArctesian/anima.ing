# Netdata: theme, components, design system

Checked 2026-12-23, from public source, not a running app.

## What it is
Netdata monitors machines through a per-node agent and a hosted Cloud sharing one dashboard. The latest agent release is v2.13.1 (2026-12-17). The kit is `@netdata/netdata-ui` 5.8.5 (React, styled-components); the chart library `netdata/charts` 7.3.7 draws with dygraphs, uPlot, d3 and easy-pie-chart. The assembled dashboard is closed source, so which kit version it ships is unverified.

## Theming
- Two JavaScript theme objects, `DefaultTheme` (light) and `DarkTheme`, hold `constants`, `colors` and `shadows`.
- Colours have two layers: a numbered raw palette (`green100`, `grey125`) and named roles (`controlBorder`, `tableRowBorder`, `offline`). Many roles are literal hex instead of palette references.
- Dark reuses the constants and overrides one, the soft-pill tint (8% to 13%).
- Users pick Light or Dark in profile settings; Dark is the product default.
- The scrim picks light or dark from the luminance of `mainBackground`. Buttons accept a `colorPalette` override.

## Tokens

| Role | Light | Dark |
|---|---|---|
| mainBackground | #F6F8F6 | #171D19 |
| panel | #FFFFFF | #202723 |
| sideBar | #F0F3F0 | #1B231E |
| text | #2D3E33 | #D5DDD7 |
| textLite | #5C6A61 | #98A69D |
| borderSecondary | #DEE6E0 | #344239 |
| tableRowBorder | #EEF0EE | #29312C |
| controlBorder (field edge) | #828C85 | #7A847E |
| primary | #007830 | #00AB44 |
| segmentedAccentText | #1d6470 | #93c9cb |
| error fill | #DB162F | #DB162F |
| warning fill | #A05E00 | #BF7100 |
| statusSuccessText | #006729 | #1fc463 |
| statusErrorText | #c4122a | #ff6b7a |
| statusWarningText | #804B00 | #f5b638 |
| offline | #A2ACA5 | #4E5751 |
| metricGap | #E0DCD5 | #312E27 |
| chartSeries1 to 4 | #1d6470 #6b4fbf #5b6b7a #9c4f78 | #93c9cb #a58be0 #b4c0cc #d58fb0 |

Neutrals are green-tinted: a raw ramp from `grey05` #040505 to `grey195` #F6F7F7. Status has separate tokens for fill, soft tint, status text and text on a soft pill. AI actions have their own blue family.

## Type, shape and density
- IBM Plex Sans 400/500/600/700; monospace is the system stack, not Plex Mono.
- Size/line in px: 11/13, 12/14, 13/16 (body), 15/20, 17/18, 25/32; headings 13 to 27.
- One control ladder for buttons, fields, selects and icon buttons: 24, 30, 32 px high with 12, 13, 14 px text.
- Spacing sub-unit 4 px (`SIZE_UNIT` 8). Table cell padding is 6 by 8 px.
- Radius 4 px for buttons; segmented track 4 px with 2 px items. Borders 1 px.
- Pills are 18, 20, 24 px high (14 tiny).
- Floating layers share one shadow: `0 16px 40px -8px` plus `0 2px 6px`.
- Focus is a 2 px outline offset 2 px; fields draw a 2 px edge inside (border plus inset line) so overflow cannot clip it.

## Motion
Button colour changes take 140 ms ease-out, segmented items 120 ms. Entry and exit animation defaults to 200 ms. Skeletons pulse over 1.5 s or shimmer over 1 s. Button, segmented and skeleton styles honour reduced motion.

## Components
24 folders under `components`, some of them utilities: button (with groups, icon, segmented), checkbox, radio, toggle, input, select, search, tabs, table, pill, progress bar, skeleton, modal, confirmation dialog, drops (menu, popover, tooltip), sidebar, collapsible, icon, typography and layout primitives. Organisms: navigation (sortable tabs), topbar, documentation. The heavy one is a virtualised TanStack table with grouping, pinning, column visibility, filters and CSV download.

## What makes it recognisable
The chart. Each carries an anomaly-rate ribbon, and its own header filters and regroups by Nodes, Instances, Dimensions and Labels, showing each item's contribution and anomaly rate. Hover adds flags for partial, overflowed or empty data. Around it: green-tinted neutrals and 13 px Plex.

## Worth taking
- **One control ladder.** Define `--control-compact: 24px; --control: 30px; --control-large: 32px` with paired text sizes and make every button, field and select use it, so rows align; enlarge for touch.
- **Data-absence tokens.** Add distinct `stale`, `offline` and `metric-gap` colours, and mark partial or empty data in charts. A silent machine should not look healthy or zero.
- **Text colour per status, separate from fill.** Add `--error-text`, `--warn-text`, `--ok-text` and soft-pill text, set per mode, to meet contrast in both.
- **Anomaly ribbon.** A thin strip under each metric chart showing when behaviour was unusual. It suits dense or single-problem layouts.
- **Filter in the chart header.** Let the breakdown menus show each item's share, so picking a machine or agent is also the diagnosis.
- **Inset field focus** for dense panes that clip outlines.

## Avoid
- A colour map with hundreds of screen-specific roles (onboarding, date picker, "insights") and literal hex beside palette references. It is hard to keep consistent.
- 8 and 9 px text styles.
- Green as brand, primary action and success at once; it blurs "clickable" with "healthy". (My judgement.)

## Licence
`netdata-ui`, `charts` and the agent are GPL-3.0 (agent "or later"). Copying code into a non-GPL app brings GPL obligations; reimplement instead. The shipped dashboard is under Netdata Cloud UI License 1.0: no modification, no reverse engineering, use only with Netdata components.

## Not found
- Any high-contrast theme, user theme editor or follow-system option.
- A fixed table row height, or phone-specific density.
- A mobile app design source, a public design site or Figma file.
- Which components and tokens the closed dashboard actually uses.

## Sources
- https://github.com/netdata/netdata/releases/tag/v2.13.1
- https://github.com/netdata/netdata-ui (commit dd114011, 2026-12-14)
- https://github.com/netdata/netdata-ui/tree/master/src/theme
- https://github.com/netdata/netdata-ui/blob/master/src/components/typography/typography.js
- https://github.com/netdata/netdata-ui/blob/master/src/components/button/styled.js
- https://github.com/netdata/netdata-ui/blob/master/src/mixins/focusRing.js
- https://github.com/netdata/charts
- https://learn.netdata.cloud/docs/cloud/manage/themes
- https://learn.netdata.cloud/docs/dashboards-and-charts/netdata-charts
- https://app.netdata.cloud/LICENSE.txt
