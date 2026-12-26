# React Aria and React Spectrum 2

## What it is
Adobe's two React layers. React Aria Components 1.23.0 supplies behaviour and accessibility with no styles. React Spectrum 2 (`@react-spectrum/s2` 1.9.0) is Adobe's styled system built on it. Both released 2026-12-02. S2 looks soft and neutral: grey layers, blue accent, pill buttons, rounded surfaces, heavy headings.

## Theming
- S2 styles are written with a build-time `style()` macro. Colours compile to `light-dark()`, and `color-scheme` picks the side. `Provider` follows the system unless `colorScheme` is set, and takes a `background` of `base`, `layer-1` or `layer-2`.
- Raw scales feed semantic names (`neutral`, `neutral-subdued`, `accent`, `negative`, `layer-1`). Hover and press mostly mean "one stop up the scale".
- Forced-colors (Windows high contrast) is written into component styles with system colours.
- Component `styles` props accept only layout overrides, not colour or padding. I found no user-theme API.
- The separate React Aria starter kit is plain CSS: one `--tint` variable generates a 16-step OKLCH scale, and dark mode swaps the lightness steps.

## Tokens
From `@adobe/spectrum-tokens` 14.15.0, values in rgb.

| Token | Light | Dark |
|---|---|---|
| background-base | 255,255,255 | 17,17,17 |
| background-layer-1 | 248,248,248 | 27,27,27 |
| background-layer-2 / elevated | 255,255,255 | 34,34,34 |
| gray-100 | 233,233,233 | 44,44,44 |
| gray-300 | 218,218,218 | 57,57,57 |
| neutral-subdued content | 80,80,80 | 175,175,175 |
| neutral content | 41,41,41 | 219,219,219 |
| accent background | 59,99,251 | 64,105,253 |
| focus indicator | 75,117,255 | 64,105,253 |
| positive background | 5,131,78 | 6,136,80 |
| notice background | 252,125,0 | 224,100,0 |
| negative background | 215,50,32 | 223,52,34 |

Icons and dots use separate "visual" values, for example negative 240,56,35 light and 252,67,46 dark.

## Type, shape and density
- Fonts: Adobe Clean Spectrum, Source Serif fallback for serif, Source Code Pro for code.
- UI sizes (desktop / touch): 11/13, 12/15, 14/17, 16/19, 18/22 px. UI line height slides from 1.3 to 1.15 as size grows; body and code use 1.5.
- Radius: 4, 8 (default), 10, 16 px; buttons are pills. Focus ring: 2 px with a 2 px gap.
- Control heights: 20, 24, 32, 40, 48 (XS to XL).
- Table rows: compact 32, regular 40, spacious 48; touch 40, 50, 60. Header 32, or 40 on touch.
- Without a hover-capable fine pointer, `--s2-scale` becomes 1.25 and the base font 17. Touch is detected by input, not width.
- Shadows have three named levels (emphasized, elevated, dragged), each of three layers. Ambient colour is black at 0.08 light, 0.24 dark.

## Motion
- Default transition 150 ms, `cubic-bezier(0.45, 0, 0.4, 1)`; exit curve `cubic-bezier(0.5, 0, 1, 1)`.
- Popover and tooltip: 200 ms fade and small slide. Dialog: 250 ms in after a 160 ms delay, 130 ms out.
- Pressed buttons sink slightly through a perspective transform.
- Skeleton and side navigation check `prefers-reduced-motion`. I did not verify the other components.

## Components
React Aria's home page claims over 50. S2 covers actions, forms, pickers, date and colour inputs, TableView, ListView, TreeView, CardView, SideNav, Tabs, ActionBar, Toast, InlineAlert, StatusLight, Meter, Skeleton and IllustratedMessage. React Aria also ships Virtualizer, drag and drop, Autocomplete, Sheet and Wizard.

TableView has `density`, `overflowMode` (truncate by default, or wrap), a quiet variant, and `selectionStyle` checkbox or highlight.

## What makes it recognisable
- Pill buttons beside generously rounded surfaces, on pure neutral greys.
- One scale factor that enlarges the whole interface for touch.

## Worth taking
1. **Density as one table setting.** Offer 32 / 40 / 48 rows from one variable, with a truncate-or-wrap switch. The ruled table and control room directions can then share a component.
2. **Scale by input type.** Under `@media not ((hover: hover) and (pointer: fine))`, multiply control heights by 1.25 and use a larger base font. A narrow desktop pane stays dense while phones get 40 px targets.
3. **Merged selection.** Adjacent selected rows share one outline and tint, with inner borders removed. Useful for bulk actions across machines. Row states are mixes over the row background: hover 7%, press 10%.
4. **Two sets of status colour.** Separate fill values (which carry text) from brighter icon and dot values, per theme. Fits fleet and agent health.
5. **State as data attributes.** React Aria exposes `data-pressed`, `data-selected`, `data-focus-visible`. Use the same names in Svelte so CSS has one state vocabulary. Also write `light-dark()` once per token if the app's webviews support it.

## Avoid
- Pill buttons and 8 to 16 px radii clash with 2 and 4 px corners.
- Pure greys and saturated blue would dilute a cool-grey, blue-green identity.
- The React-bound macro pipeline is too heavy for plain CSS.

## Licence
The repository and `spectrum-design-data` are Apache-2.0. Copying code or token values is allowed if you keep the licence and notices and mark changed files. No trademark rights are granted. Adobe Clean loads from Adobe's font service; do not reuse it. I did not check icon or illustration terms.

## Not found
- Design guidance from spectrum.adobe.com beyond colour principles, and whether its values match S2.
- Official density or phone layout guidance.
- A supported way to re-brand S2.

## Sources
- https://react-aria.adobe.com/
- https://react-spectrum.adobe.com/styling
- https://spectrum.adobe.com/page/color-fundamentals/
- https://github.com/adobe/react-spectrum/releases
- https://github.com/adobe/react-spectrum/tree/main/packages/@react-spectrum/s2 (`style/spectrum-theme.ts`, `style/tokens.ts`, `src/Provider.tsx`, `src/page.macro.ts`, `src/style-utils.ts`, `src/TableView.tsx`, `src/Modal.tsx`, `src/Popover.tsx`, `src/Skeleton.tsx`)
- https://unpkg.com/@adobe/spectrum-tokens@14.15.0/dist/json/variables.json
- https://github.com/adobe/react-spectrum/blob/main/starters/docs/src/theme.css
