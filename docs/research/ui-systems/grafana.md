# Grafana and Saga

Checked 2026-12-23; latest release v13.4.1 (2026-12-22). Values are from `main` unless marked.

## What it is

Grafana is an observability web app of dashboards, logs and alerts. Saga is its design system [1]. The React library is `@grafana/ui`, on Emotion, Floating UI, React Aria, Downshift, react-select and uPlot [2].

A "visual refresh" entered public preview around 13.3 [3][4]. In v13.4.1 its flag, `grafana.visualDesignRefresh`, is off by default; on `main` it is on [5].

## Theming

`createTheme` builds a typed TypeScript object covering colour, spacing, shape, type, shadows, components, charts and motion [6]. A theme file is JSON holding only overrides, checked against a schema [7]. Missing values are derived: a status colour's `main` yields text, border, emphasis, contrast text and faint "subtle" fills [8].

The picker offers Dark, Light and System, plus colour-blind and novelty themes [7]. Tritanopia Dark raises the contrast threshold from 3 to 4.5 and swaps chart hues [9]. With the refresh on, Dark and Light map to the refresh files [10]. No high-contrast theme found.

## Tokens

Refresh theme [11][12][13]:

| Role | Light | Dark |
|---|---|---|
| canvas | `#ffffff` | `#040608` |
| page | `#fafafa` | `#090b0f` |
| primary surface | `#ffffff` | `#111419` |
| secondary surface | `#f0f0ef` | `#191d22` |
| text / secondary | `#2c2b2a` / `#5c5b5a` | `#c9ced4` / `#9299a2` |
| border weak / medium / strong | `#ebebea` / `#dddcdb` / `#b0afae` | `#202429` / `#282d33` / `#40454d` |
| primary button (neutral) | `#121111` | `#dadee3` |
| accent (selection, checks) | `#c46d2d` | `#c46d2d` |
| error / warning / success / info (500) | `#d93c4e` `#a47823` `#3b9368` `#527fc6` | same |

Light neutrals are warm, dark cool. Per the palette comment, shade 500 reaches 3:1 on both grounds, and shades seven steps apart reach 4.5:1 [13].

The older default (v13.4.1 unflagged) uses canvas `#fbfbfb` / `#111217`, surface `#ffffff` / `#181b1f` and primary blue `#3871dc` / `#3d71d9` [8][14].

## Type, shape and density

- **Type:** Inter and Roboto Mono; base 14/22, small 12/18, even numbers enforced. Sizes 12, 14, 18, 22, 24, 28 [15]; the refresh uses 12, 14, 16, 20, 22, 24 with heavier headings [11].
- **Radius:** code default 4/6/10 px, refresh 4/8/12 [16][11]. Saga still says 2 px [17].
- **Spacing:** 8 px grid with 2, 4 and 12 px steps [18].
- **Controls:** 24/32/48 px; refresh medium 28, large 36 [19][11].
- **Tables:** header 34, line 22, cell padding 6 px [20].
- **Elevation:** three shadows: on-page, overlay, modal [21].
- **Phone:** breakpoints 544, 769, 992, 1200, 1440, plus container queries [23]. No phone density mode.

## Motion

Durations are 150, 200, 250, 300 (standard) and 375 ms, with 225 entering and 195 leaving; standard easing `cubic-bezier(0.4, 0, 0.2, 1)`, credited to Material UI [24]. A helper writes reduced-motion queries. The panel loading icon spins only without that preference, else shows an hourglass [25].

## Components

The `grafana-ui` components folder has 117 entries [26]. Notable: PanelChrome (one frame with title, status, menu, loading), TableNG, Splitter, Sidebar, Drawer, Toggletip, Combobox, ConfirmButton, EmptyState, Sparkline. Saga patterns: Alert, Empty State, Forms, Navigation, Save [27].

## What makes it recognisable

The panel: a titled, bordered box on a darker canvas, tiled in a grid. Orange marks brand and selection. In the refresh the main button turns neutral [11][22].

## Worth taking

1. **Split action colour from state colour.** `primary` is the main action; `accent` is checks, focus and selection [22]. Decide what blue-green means (selected, focused, on) and test a neutral ink primary button, so accent is not read as "healthy".
2. **Derive status sets** from one value each: text, border, subtle fill (15% alpha), subtle border (25%) [8]. Use CSS `color-mix()` instead of hand-picked pairs per theme.
3. **Number the ramps so a fixed step gap means 4.5:1** [13], then test it.
4. **One pane frame with status slots** [26]. In the control room, every pane gets the same header: title, status, loading/cancel, menu. A stale machine shows in one predictable place.
5. **Alerts by severity** [28]: errors persist until fixed; toasts need no action. Use this to decide what may take the one-attention slot.
6. **Opaque table tokens** for header, divider, hover, selected and stripe [19], so sticky headers and stacked states do not bleed in the ruled table.

## Avoid

- Two live default looks and old aliases beside new names [6][15].
- 8 and 12 px radii and 48 px large controls: wrong for a tight 2 and 4 px app.
- Trusting Saga pages for values [17].

## Licence

The repository is AGPL-3.0-only by default. `packages/grafana-ui`, `packages/grafana-data` and two icon folders (solid, unicons) are Apache-2.0 [29]. Copying means keeping notices and marking changes. `public/app` is AGPL.

## Not found

- A licence for Saga's docs or Figma files; the `grafana/design-system` repository returned 404.
- Saga pages on motion, density or theming.
- Focus ring sizes, phone row heights, touch targets.

## Sources

Paths are under https://github.com/grafana/grafana/blob/main/ ; `T/` is `packages/grafana-data/src/themes/`.

1. https://grafana.com/developers/saga/about/overview/
2. `packages/grafana-ui/package.json`
3. https://grafana.com/blog/an-early-look-at-the-grafana-ui-refresh-building-a-clearer-more-consistent-user-experience (2026-11-12)
4. https://grafana.com/docs/grafana/latest/whatsnew/whats-new-in-v13/whats-new-in-v13-3/
5. `pkg/services/featuremgmt/registry.go` (and at v13.4.1)
6. `T/createTheme.ts`
7. `T/registry.ts`
8. `T/createColors.ts`
9. `T/themeDefinitions/tritanopia_dark.json`
10. `public/app/core/utils/ConfigProvider.tsx`
11. `T/themeDefinitions/visual_refresh_dark.json`
12. `T/themeDefinitions/visual_refresh_light.json`
13. `T/palette_new.ts`
14. `T/palette.ts`
15. `T/createTypography.ts`
16. `T/createShape.ts`
17. https://grafana.com/developers/saga/styling/border-radius/
18. `T/createSpacing.ts`
19. `T/createComponents.ts`
20. `packages/grafana-ui/src/components/Table/TableNG/constants.ts`
21. `T/createShadows.ts`
22. https://grafana.com/developers/plugin-tools/migration-guides/visual-design-refresh
23. `T/breakpoints.ts`
24. `T/createTransitions.ts`
25. `packages/grafana-ui/src/components/PanelChrome/LoadingIndicator.tsx`
26. https://github.com/grafana/grafana/tree/main/packages/grafana-ui/src/components
27, 28. https://grafana.com/developers/saga/patterns/alert/
29. https://github.com/grafana/grafana/blob/main/LICENSING.md
