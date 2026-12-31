# MUI (Material UI)

## What it is

Material UI is a React component library that implements Google's Material Design. Current release: v9.6.0, 23 November 2026 [1]; v9.0 shipped 8 April 2026 [2]. The stock look is white or near-black surfaces, Roboto, a Material blue accent, uppercase buttons, elevation shadows and a touch ripple. Styling uses Emotion [2].

## Theming

- `createTheme()` builds one JavaScript object: palette, typography, spacing, shape, breakpoints, shadows, motion, transitions, zIndex and per-component overrides [3].
- Components are restyled through `components` entries.
- Opt-in CSS variables (prefix `--mui`) support extra colour schemes, tab sync and flicker-free dark mode [4].
- With `colorSchemes`, the default mode is `system`; the user's choice is kept in `localStorage`, and a small init script prevents a flash [5]. The scheme can switch by media query, class or data attribute [6].
- A palette intent needs only `main`. `light`, `dark` and `contrastText` are derived (tonal offset 0.2, contrast threshold 3) [7].
- Accessibility and density are layered as separate theme wrappers: `enhanceHighContrast` (forced-colors, system colour keywords, 9.1.0) [8] and `unstable_enhanceDensity` (9.6) [9].

## Tokens

| Token | Light | Dark |
|---|---|---|
| background default / paper | #fff / #fff | #121212 / #121212 |
| text primary | rgba(0,0,0,.87) | #fff |
| text secondary | rgba(0,0,0,.6) | rgba(255,255,255,.7) |
| text disabled | rgba(0,0,0,.38) | rgba(255,255,255,.5) |
| divider | rgba(0,0,0,.12) | rgba(255,255,255,.12) |
| action hover | .04 black | .08 white |
| action selected | .08 black | .16 white |
| primary main | #1976d2 | #90caf9 |
| error main | #d32f2f | #f44336 |
| warning main | #ed6c02 | #ffa726 |
| info main | #0288d1 | #29b6f6 |
| success main | #2e7d32 | #66bb6a |

Values from [7] and the colour files [10]. Neutrals are pure grey: 50 #fafafa, 100 #f5f5f5, 200 #eee, 300 #e0e0e0, 400 #bdbdbd, 500 #9e9e9e, 600 #757575, 700 #616161, 800 #424242, 900 #212121.

## Type, shape and density

- Font: Roboto, Helvetica, Arial. Base 14px; weights 300/400/500/700 [11].
- Sizes: 96, 60, 48, 34, 24, 20 (h1 to h6); 16 and 14 (body, subtitle); button 14/500 uppercase; caption and overline 12 [11].
- Shape: one radius, 4px [12]. Spacing unit 8px [13]. Breakpoints 0, 600, 900, 1200, 1536 [14].
- Elevation: 25 shadow levels [15]. In dark mode, raised Paper also gets a white overlay that grows with elevation; an outlined variant uses a 1px divider border instead [16].
- Default button padding is 6px 16px, minimum width 64px [17]. Table cells pad 16px, or 6px 16px when small [18]. Toolbar is 56px, 64px from 600px up, 48px in landscape below that [19].
- Density preset: control height 32px (small 28, large 44), icons 16px, steps 4/8/12/16/24/32/48, table rows 40px (small 36). Small controls keep at least a 24px hit area. Sizes ship as CSS variables, so one region can be made denser by overriding them [9].
- MUI X Data Grid offers compact, standard and comfortable density [20].

## Motion

- Durations: 150, 200, 250, 300 (standard), 375ms; entering 225, leaving 195 [21].
- Easing: in-out `cubic-bezier(0.4,0,0.2,1)`, out `(0,0,0.2,1)`, in `(0.4,0,1,1)`, sharp `(0.4,0,0.6,1)` [21].
- Ripple lasts 550ms [22].
- Reduced motion has `never`, `system` and `always`; the default is `never` [23][24].

## Components

The catalogue page lists 59 entries, including 2 Lab and 10 utilities; NumberField and Menubar are marked new and not counted there [25]. Notable: Autocomplete, Table, List, Drawer, Dialog, Snackbar, Skeleton, Tabs, Stepper, Transfer List, Speed Dial. Data Grid, charts and pickers are in MUI X [2].

Keyboard focus: since 9.4, `focusVisible: true` draws a 2px primary outline at 2px offset, inset on components such as Tab, with a second shadow layer on coloured bars. It is opt-in [26].

## What makes it recognisable

The ripple, and elevated Paper with uppercase medium-weight buttons on 4px corners.

## Worth taking

1. **Two sizing variables for density.** Define `--control-h` (32px) and `--icon` (16px); derive small as minus 4, large as plus 12, rows as control plus 4 or 8. A dense multi-pane view then overrides two variables on its pane, not each component [9].
2. **Separate visual size from hit size.** Keep 28px controls in tables but extend the touch area with a transparent `::before` to at least 24px (more on phone), reserving the space so neighbours do not overlap [9].
3. **A two-layer focus ring as tokens.** 2px outline, 2px offset, inset inside clipped rows and tabs, and a ring colour override on tinted status bars [26].
4. **A forced-colors layer.** One `@media (forced-colors: active)` block mapping selected, active, disabled and border states to `SelectedItem`, `Highlight`, `GrayText`, `ButtonBorder` [8]. Without it, state shown only by tint disappears.

## Avoid

- Pure neutral greys, uppercase buttons and ripple: they would replace the app's cool greys and read as generic Material.
- Shadow ladders and dark-mode overlays: 25 levels is far more than a ruled, 2 and 4px design needs.
- Reduced motion off by default. Honour `prefers-reduced-motion` from the start.

## Licence

`@mui/material` is MIT [27]: code may be copied or ported if the copyright and licence notice travel with it. MUI X has MIT and commercial Pro/Premium tiers [2]; do not copy Pro or Premium code.

## Not found

- No compact row height for the Data Grid modes in the page read.
- No phone-specific density or touch-target rule.
- Secondary (purple) hex values were not read.

## Sources

Base for [R]: https://github.com/mui/material-ui/blob/v9.6.0

1. https://github.com/mui/material-ui/releases/tag/v9.6.0
2. https://mui.com/blog/introducing-mui-v9/
3. [R]/packages/mui-material/src/styles/createThemeNoVars.js
4. https://mui.com/material-ui/customization/css-theme-variables/overview/
5. https://mui.com/material-ui/customization/dark-mode/
6. https://mui.com/material-ui/customization/css-theme-variables/configuration/
7. [R]/packages/mui-material/src/styles/createPalette.js
8. [R]/packages/mui-material/src/styles/enhanceHighContrast.ts
9. https://mui.com/material-ui/experimental-api/enhance-density/
10. [R]/packages/mui-material/src/colors/grey.ts (and siblings)
11. [R]/packages/mui-material/src/styles/createTypography.js
12. [R]/packages/mui-system/src/createTheme/shape.ts
13. [R]/packages/mui-system/src/createTheme/createSpacing.ts
14. [R]/packages/mui-system/src/createBreakpoints/createBreakpoints.ts
15. [R]/packages/mui-material/src/styles/shadows.js
16. [R]/packages/mui-material/src/Paper/Paper.js
17. [R]/packages/mui-material/src/Button/Button.js
18. [R]/packages/mui-material/src/TableCell/TableCell.js
19. [R]/packages/mui-material/src/styles/createMixins.js
20. https://mui.com/x/react-data-grid/accessibility/
21. [R]/packages/mui-material/src/styles/createTransitions.js
22. [R]/packages/mui-material/src/ButtonBase/TouchRipple.js
23. [R]/packages/mui-material/src/styles/createMotion.js
24. https://mui.com/material-ui/transitions/#reduced-motion
25. https://mui.com/material-ui/all-components/
26. https://mui.com/material-ui/customization/focus-visible/
27. [R]/LICENSE
