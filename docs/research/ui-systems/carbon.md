# IBM Carbon

## What it is
IBM's open-source design system: tokens, styles, components and guidance. Release read: v11.123.0, 16 December 2026 [1]. Flat and square, with neutral grays and one blue.

## Theming
- Four themes: White (default), Gray 10, Gray 90, Gray 100 [2].
- Token names state a role and stay fixed; themes change only values [2]. Sources are DTCG JSON files per theme [3].
- A "zone" class (`.cds--g100` and so on) sets custom properties and `color-scheme` on a subtree [4].
- Layering: light themes alternate white and Gray 10; dark themes get lighter per level [5]. Layer classes repoint `layer`, `field` and `border` tokens, so a component need not know its depth [6][3].
- Custom values go through Sass `with` [2].
- No high-contrast theme found; under `prefers-contrast`, focus outlines turn dotted [7].
- An experimental V12 has light and dark only, generated from an OKLCH specification [8]: neutral chroma 0.004 at hue 262, surface steps of 0.03 (light) and 0.04 (dark) lightness, placeholder text solved to 4.5:1 and strong borders to 3:1 on surfaces [9].

## Tokens
Current v11, Gray 10 (light) and Gray 100 (dark) unless noted [3][10].

| Token | Light | Dark |
|---|---|---|
| background | #f4f4f4 (White theme #ffffff) | #161616 |
| layer-01 / 02 / 03 | #ffffff / #f4f4f4 / #ffffff | #262626 / #393939 / #525252 |
| layer-hover-01 | #e8e8e8 | #333333 |
| layer-selected-01 | #e0e0e0 | #393939 |
| background-hover | #8d8d8d at 12% | #8d8d8d at 16% |
| border-subtle-00 | #c6c6c6 | #393939 |
| border-strong-01 | #8d8d8d | #6f6f6f |
| text-primary / secondary | #161616 / #525252 | #f4f4f4 / #c6c6c6 |
| text-helper | #6f6f6f | #a8a8a8 |
| interactive / link-primary | #0f62fe / #0f62fe | #4589ff / #78a9ff |
| focus / focus-inset | #0f62fe / #ffffff | #ffffff / #161616 |
| support-error / success | #da1e28 / #24a148 | #fa4d56 / #42be65 |
| support-warning / info | #f1c21b / #0043ce | #f1c21b / #4589ff |
| caution-major / undefined | #ff832b / #8a3ffc | #ff832b / #a56eff |
| overlay | black 60% | black 60% |

V12 experimental, light / dark: layer-01 #f4f5f8 / #151618; layer-02 #ffffff / #1e1f21; text-primary #1e1f21 / #eaebee [8].

## Type, shape and density
- IBM Plex Sans and Mono [11]; sizes 12, 14, 16, 18, 20, 24, 28, 32 px and up [12]. Labels and code at 12/16 with 0.32px tracking; `heading-01` 14px semibold [13].
- Spacing: 2, 4, 8, 12, 16, 24, 32, 40, 48 px and up. Radius tokens: 0, 2, 4, 8, 16, 24, pill [14]. Buttons use 0 [15]; some tags 16px [16].
- Focus: 2px outline, inset 2px [7].
- Control heights 24, 32, 40, 48, 64, 80 px, set or clamped by a container; padding condensed 8px or normal 16px [17].
- Table rows 24, 32, 40, 48, 64 px; 64 is for two lines [18].
- Breakpoints 320, 672, 1056, 1312, 1584 px; 4, 8 or 16 columns [19].

## Motion
Durations 70, 110, 150, 240, 400, 700 ms [20]. "Productive" style for task work, "expressive" for rare important moments [21]. Productive easing: standard (0.2, 0, 0.38, 0.9), entrance (0, 0, 0.38, 0.9), exit (0.2, 0, 1, 0.9) [20]. Guidance asks for alternatives to animated state changes [21]; reduced motion is handled per component [22].

## Components
146 React component folders, including variants and helpers [23]. Relevant: DataTable, ContainedList, UIShell, SidePanel, Resizer, TreeView, ShapeIndicator, IconIndicator, BadgeIndicator, InlineLoading, Notification, CodeSnippet, Layer, Theme [23].

Status pattern [24]: icons where there is room, shapes for dense scanning, badges on header buttons. Colour is never the only cue; non-text contrast at least 3:1; a group shows its most urgent child; no indicator without significance. The page disagrees with itself on two or three cues.

## What makes it recognisable
- Square controls, IBM Plex, a strong blue on neutral gray.
- Depth from alternating or stepped surfaces with named layers.

## Worth taking
1. **Layer tokens.** Set `--layer`, `--field` and `--border-subtle` under `[data-layer]`, so rows and inputs work unchanged in the main view, side panel or dialog. Helps the multi-pane direction most.
2. **Theme zones.** Scope theme properties to `[data-theme]` on any element, so a terminal pane stays dark in a light app.
3. **One density knob.** Controls and rows read `--control-h`: 24 or 32px in panes, 48px on phone (our suggestion; no Carbon phone rule found).
4. **Status shapes.** A distinct shape plus label per machine and agent state, including unknown; groups show the worst child. The attention page lists only states that need action.
5. **Tested contrast.** Check the neutral ramp in both modes against 4.5:1 text and 3:1 strong borders.

## Avoid
- The full token set: 234 entries in the White theme file, including syntax, AI and chat [3].
- Four themes and Sass configuration.
- Carbon blue and square buttons: they read as IBM and clash with a blue-green accent and 2 and 4px corners.

## Licence
Apache-2.0 [25]. Copied code or token files must keep licence and copyright notices and mark changes; no trademark rights, so no IBM name or logos. IBM Plex's licence was not checked.

## Not found
Phone density or touch-target rules; a high-contrast theme; a global reduced-motion rule; a V12 release date; shadow scale values.

## Sources
1. https://github.com/carbon-design-system/carbon/releases/latest
2. https://carbondesignsystem.com/elements/themes/overview/
3. https://github.com/carbon-design-system/carbon/tree/main/packages/themes/tokens/themes
4. https://github.com/carbon-design-system/carbon/blob/main/packages/styles/scss/_zone.scss
5. https://carbondesignsystem.com/elements/color/overview/
6. https://github.com/carbon-design-system/carbon/blob/main/packages/styles/scss/_layer.scss
7. https://github.com/carbon-design-system/carbon/blob/main/packages/styles/scss/utilities/_focus-outline.scss
8. https://github.com/carbon-design-system/carbon/tree/main/packages/themes/tokens/next
9. https://github.com/carbon-design-system/carbon/blob/main/packages/themes/src/theme-generator/specification.ts
10. https://github.com/carbon-design-system/carbon/blob/main/packages/colors/tokens/colors.tokens.json
11. https://github.com/carbon-design-system/carbon/blob/main/packages/type/src/fontFamily.ts
12. https://github.com/carbon-design-system/carbon/blob/main/packages/type/src/scale.ts
13. https://github.com/carbon-design-system/carbon/blob/main/packages/type/src/styles.ts
14. https://github.com/carbon-design-system/carbon/blob/main/packages/layout/tokens/layout.tokens.json
15. https://github.com/carbon-design-system/carbon/blob/main/packages/styles/scss/components/button/_button.scss
16. https://github.com/carbon-design-system/carbon/blob/main/packages/styles/scss/components/tag/_tag.scss
17. https://github.com/carbon-design-system/carbon/blob/main/packages/styles/scss/utilities/_layout.scss
18. https://carbondesignsystem.com/components/data-table/style/
19. https://github.com/carbon-design-system/carbon/blob/main/packages/grid/scss/_config.scss
20. https://github.com/carbon-design-system/carbon/blob/main/packages/motion/tokens/motion.tokens.json
21. https://carbondesignsystem.com/elements/motion/overview/
22. https://github.com/carbon-design-system/carbon/blob/main/packages/styles/scss/components/tile/_tile.scss
23. https://github.com/carbon-design-system/carbon/tree/main/packages/react/src/components
24. https://carbondesignsystem.com/patterns/status-indicator-pattern/
25. https://github.com/carbon-design-system/carbon/blob/main/LICENSE
