# Material 3 and Material 3 Expressive

## What it is

Google's open design system. Expressive (2025) adds springier motion, more shapes and emphasised type. Compose Material 3 1.5.0 (18 November 2026) made most of it stable [1][2]. Material Web (v2.5.0, July 2026) is in maintenance mode [3].

## Theming

Tokens layer as palettes, system roles, then component tokens [4].

Colour schemes are computed. Material Color Utilities uses the HCT colour space; inputs include a source colour, a variant (neutral, tonal spot, vibrant, expressive and others), light or dark, a contrast level from -1 to 1 and a platform (phone or watch) [5][6]. Token files give light and dark at standard, medium and high contrast [4].

## Tokens

Baseline purple scheme, Material Web tokens 34.0.21 [4][7]; Compose is on 41.1.19 [8].

| Role | Light | Dark |
|---|---|---|
| surface | #fef7ff | #141218 |
| surface-container-low | #f7f2fa | #1d1b20 |
| surface-container | #f3edf7 | #211f26 |
| surface-container-highest | #e6e0e9 | #36343b |
| on-surface | #1d1b20 | #e6e0e9 |
| on-surface-variant | #49454f | #cac4d0 |
| outline | #79747e | #938f99 |
| outline-variant | #cac4d0 | #49454f |
| primary | #6750a4 | #d0bcff |
| primary-container | #eaddff | #4f378b |
| error | #b3261e | #f2b8b5 |
| error-container | #f9dedc | #8c1d18 |

No warning, success or info roles were seen.

State layers tint with the content colour: hover 0.08, focus 0.10, pressed 0.10, dragged 0.16; disabled 0.38. Focus ring: 3px, 2px outside or 3px inset [4].

## Type, shape and density

- Default face: Roboto Flex [9].
- Size/line in px at a 16px root: body 16/24, 14/20, 12/16; label 14/20, 12/16, 11/16; title 22/28, 16/24, 14/20; headline 32/40 to 24/32; display 57/64 to 36/44 [4].
- Emphasised twins: 400 becomes 500, label-large 500 becomes 600 [4].
- Corners: 0, 4, 8, 12, 16, 20, 28, 32, 48px and full [4].
- Elevation: 0, 1, 3, 6, 8, 12px; surfaces also step through five container tones [4].
- Buttons: 32, 40, 56px for extra small, small, medium [10].
- Lists: 56, 72, 88px for one, two, three lines; web data table header 56px, row 52px [4].
- Minimum touch target 48dp [11].
- Compose has denser sizing when a mouse or trackpad is present (small button 36dp, not 40dp), behind a flag that is off by default [12][13].

## Motion

Springs are split into spatial (position, size, shape) and effects (colour, opacity). Damping/stiffness [14]:

| Spring | Expressive spatial | Standard spatial | Effects (both) |
|---|---|---|---|
| fast | 0.6 / 800 | 0.9 / 1400 | 1.0 / 3800 |
| default | 0.8 / 380 | 0.9 / 700 | 1.0 / 1600 |
| slow | 0.8 / 200 | 0.9 / 300 | 1.0 / 800 |

Effects never overshoot. Web tokens also give durations of 50 to 1000ms; standard easing is cubic-bezier(0.2, 0, 0, 1) [4]. Reduced-motion behaviour was not checked.

## Components

Compose covers the usual set, plus button groups, split buttons, FAB menu, toolbars, segmented, reorderable and reveal lists, wavy and loading indicators and scrollbars [15]. The web tokens include a data table [4]; the Compose common source has no data table file [15].

## What makes it recognisable

Large rounded shapes that change on interaction (an expressive list item goes from 4px to 12px on hover, 16px when selected [16]), bouncy springs, and a palette tinted from one colour.

Google reports over 18,000 research participants and key elements spotted up to four times faster; it also reports that breaking familiar patterns hurt usability and some users preferred calmer designs [17]. Vendor figures.

## Worth taking

1. **Surfaces by tone.** Add `--surface-lowest` to `--surface-highest` to the grey ramp. Rail, list, detail and popover each take one, so dense panes need fewer borders.
2. **One state-layer rule.** Replace per-component hover colours with `color-mix()` of the text colour at 8% hover, 10% focus and press.
3. **Split motion tokens.** Position and size may overshoot slightly; status colour and opacity never. Use the standard scheme.
4. **Density follows the pointer.** Smaller control heights under `pointer: fine`, large targets under `coarse`.
5. **Contrast as a theme axis.** High-contrast overrides for light and dark, driven by `prefers-contrast`.
6. **Paired emphasis.** A Plex Sans 500 or 600 twin per text token marks the item needing attention without a bigger size.

## Avoid

- Pill corners, shape morphing and bounce: they fight 2 and 4px corners and an all-day tool.
- 52px rows and 56px list items on desktop.
- Generated wallpaper palettes: status colours must stay fixed, and you would add warning and success roles yourself.

## Licence

Material Color Utilities and Material Web are Apache-2.0 [3][5]; so is AndroidX source. Copied code must keep notices and the licence, and mark changes. Reimplementing token numbers in CSS is the simpler route. Licensing of m3.material.io text was not checked.

## Not found

- m3.material.io returned little to a plain fetch; its density, desktop and layout guidance was not read.
- No Google web component release of Expressive was found.

## Sources

1. https://developer.android.com/blog/posts/jetpack-compose-november-2026-release
2. https://developer.android.com/jetpack/androidx/releases/compose-material3
3. https://github.com/material-components/material-web
4. https://github.com/material-components/material-web/tree/main/tokens/versions/latest/sass
5. https://github.com/material-foundation/material-color-utilities
6. https://github.com/material-foundation/material-color-utilities/blob/main/typescript/dynamiccolor/dynamic_scheme.ts
7. https://github.com/material-components/material-web/blob/main/tokens/versions/latest/sass/_md-ref-palette.scss

Compose paths are under https://github.com/androidx/androidx/tree/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3

8. tokens/PaletteTokens.kt
9. tokens/TypefaceTokens.kt
10. tokens/ButtonSmallTokens.kt (and XSmall, Medium)
11. InteractiveComponentSize.kt
12. PrecisionPointer.kt, ComposeMaterial3Flags.kt
13. Button.kt
14. tokens/ExpressiveMotionTokens.kt, tokens/StandardMotionTokens.kt
15. The directory itself
16. tokens/ListTokens.kt
17. https://design.google/library/expressive-material-design-google-research
