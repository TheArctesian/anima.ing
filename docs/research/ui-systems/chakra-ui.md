# Chakra UI

## What it is
An MIT-licensed React component library. Current release: `@chakra-ui/react` 3.38.0, 2026-11-03 [R]. Behaviour comes from Ark UI; styling is its own token and recipe system run through Emotion [P]. The default look is neutral zinc-like greys, Inter, small radii and a near-black solid button. Values are from library source on `main`, read 2026-12-23.

## Theming
- `defineConfig` is merged with `defaultConfig` by `createSystem` and passed to `ChakraProvider` [O].
- Layers: raw `tokens`, then `semanticTokens` (light/dark pairs), then `recipes` and multi-part `slotRecipes`, plus text, layer and animation styles [I]. CSS variables use the `chakra` prefix.
- Dark mode is a class (`.dark`, `.light`), switched through `next-themes`; a class on any parent forces a subtree [D][B].
- **Virtual colour:** `colorPalette="red"` on an element remaps every `colorPalette.*` reference in it and its recipes [V]. Each hue defines the same eight roles: `contrast, fg, subtle, muted, emphasized, solid, focusRing, border` [C].
- Conditions exist for `forced-colors` (named `highContrast`), `prefers-contrast` more and less, and reduced motion [B]. The default colour tokens define only light and dark [C]. No end-user theme picker was found.

## Tokens
Colours [C][H].

| Token | Light | Dark |
|---|---|---|
| bg | #FFFFFF | #09090B |
| bg.subtle | #fafafa | #111111 |
| bg.muted | #f4f4f5 | #18181b |
| bg.emphasized | #e4e4e7 | #27272a |
| bg.panel | #FFFFFF | #111111 |
| fg | #09090B | #fafafa |
| fg.muted | #52525b | #a1a1aa |
| fg.subtle | #a1a1aa | #71717a |
| border / .muted | #e4e4e7 / #f4f4f5 | #27272a / #18181b |
| border.emphasized | #d4d4d8 | #3f3f46 |
| gray.solid | #18181b | #FFFFFF |
| teal.solid | #0d9488 | #0d9488 |
| teal.fg | #0c5d56 | #5eead4 |
| fg.error | #ef4444 | #f87171 |
| fg.warning | #ea580c | #fdba74 |
| fg.success | #16a34a | #86efac |
| fg.info | #2563eb | #a3cfff |

Status backgrounds use step 50 (light) and 950 (dark).

## Type, shape and density
- Inter for body and headings; system monospace stack [F]. Sizes: 10, 12, 14, 16, 18, 20, 24, 30, 36 px and up (rem at 16) [S]. Text styles pair each with a line height (14/20, 16/24) [T].
- Radii are named by nesting level: `l1` 2px (menu item), `l2` 4px (control, menu), `l3` 6px (dialog) [N][A].
- Shadows: a soft drop plus a 1px ring in light; in dark, black at 64% plus an **inset** light hairline [W].
- Focus: buttons get a 2px outline offset 2px; inputs a 1px inside ring [B][Q]. Disabled is opacity 0.5 [L].
- Spacing step 4px, with 2px half steps [E].
- Button heights: 24, 32, 36, **40 (default)**, 44, 48, 64. Inputs: 28 to 64, default 40 [Q].
- Table cell padding: 8, 12 (default) or 16 by 12; 14px text at the first two; tabular numbers; `line` and `outline` variants, sticky header, striped, column borders, interactive rows [Q]. So rows are about 36px (`sm`) and 44px (`md`), computed.
- Phone: I found no automatic density switch in the recipes read; hover styles apply only under `(hover: hover)` [B].

## Motion
Durations 50, 100, 150, 200, 300, 400, 500ms; easings include `ease-in-smooth` `cubic-bezier(0.32, 0.72, 0, 1)` [M]. Menus open in 150ms and close in 100ms; dialog content 200/100ms; drawers 500/400ms with the smooth curve [A]. Popups scale from 0.95 or slide 0.5rem [K]. **Built-in animations ignore reduced motion**; the docs give a global override that leaves spinners and skeletons running [X].

## Components
The overview lists 117 entries, utilities included [Y]. Relevant here: Splitter, Command, Tree View, Table, Data List, Status, Stat, Timeline, Action Bar, Floating Panel, Drawer, Empty State, Toast, Kbd, Format Byte.

## What makes it recognisable
One prop (`colorPalette`) recolours any component, and each offers the same variant words: solid, subtle, surface, outline, ghost, plain [Q].

## Worth taking
1. **Eight roles per hue.** Define `--accent-*`, `--danger-*`, `--warn-*`, `--ok-*` with the same eight names, then let `[data-tone="danger"]` reassign `--tone-*`. One button, badge and row style then serves every state.
2. **Radius by nesting level.** Alias 2px and 4px to `--radius-inner` and `--radius-control`.
3. **Dark elevation as inset hairline.** Change popover, menu and dialog shadows in dark to black drop plus `inset 0 0 1px` light edge.
4. **Status dot sized in `em`** (0.64em, `forced-color-adjust: none`) [Q]: it scales with row text and keeps its colour in Windows forced colours. Pair it with a word.
5. **Splitter anatomy:** 1px rule, 8px hit strip, 24px handle, accent on hover or focus [Z]. Use for the multi-pane direction.
6. **Asymmetric timing** (in 150, out 100ms) for menus.

## Avoid
- `fg.subtle` in light (#a1a1aa on white, about 2.6:1, computed) for any text that carries meaning.
- White on `green.600` or `orange.600` solids (about 3.3:1 and 3.6:1, computed) for small labels.
- 40px default controls and 12px cell padding in a fleet list; also copying its motion without a reduced-motion rule.

## Licence
MIT, copyright Chakra Systems Inc. [G]: copying code or values is allowed if the copyright and permission notice go with substantial portions. Chakra UI Pro is a separate commercial licence [PL]; do not copy from it. The free Figma kit's licence was not checked.

## Not found
No published density or contrast guideline, high-contrast theme, official row heights or phone sizing. Rendered components were not inspected.

## Sources
`R/` = https://github.com/chakra-ui/chakra-ui/blob/main/packages/react/src/theme

[R] https://github.com/chakra-ui/chakra-ui/releases; [P] https://github.com/chakra-ui/chakra-ui/blob/main/packages/react/package.json; [B] https://github.com/chakra-ui/chakra-ui/blob/main/packages/react/src/preset-base.ts; [I] R/index.ts; [C] R/semantic-tokens/colors.ts; [H] R/tokens/colors.ts; [N] R/semantic-tokens/radii.ts and R/tokens/radius.ts; [W] R/semantic-tokens/shadows.ts; [F] R/tokens/fonts.ts; [S] R/tokens/font-sizes.ts; [T] R/text-styles.ts; [E] R/tokens/spacing.ts; [L] R/layer-styles.ts; [Q] R/recipes/button.ts, input.ts, table.ts, status.ts, badge.ts; [A] R/recipes/menu.ts, dialog.ts, drawer.ts; [M] R/tokens/durations.ts and easings.ts; [K] R/tokens/keyframes.ts; [Z] R/recipes/splitter.ts; [O] https://chakra-ui.com/docs/theming/overview; [D] https://chakra-ui.com/docs/styling/dark-mode; [V] https://chakra-ui.com/docs/styling/virtual-color; [Y] https://chakra-ui.com/docs/components/concepts/overview; [X] https://chakra-ui.com/docs/components/concepts/animation; [G] https://github.com/chakra-ui/chakra-ui/blob/main/LICENSE; [PL] https://pro.chakra-ui.com/legal/license
