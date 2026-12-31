# Base UI

## What it is

An unstyled React component library from people behind Radix, Material UI and Floating UI ([about](https://base-ui.com/react/overview/about.md)). Current release: v1.10.0, 2026-12-18 ([release](https://github.com/mui/base-ui/releases/tag/v1.10.0)). It ships behaviour and accessibility, no CSS and no tokens. The black-and-white look is only in the docs demos. It cannot be used from Svelte; its patterns can.

## Theming

The library has no theme layer. Each part offers hooks ([styling](https://base-ui.com/react/handbook/styling.md)):

- `className` and `style`, which may be functions of component state.
- State data attributes such as `data-checked`, `data-highlighted`, `data-disabled`, `data-popup-open`.
- Measured CSS variables such as `--available-height`, `--anchor-width`, `--transform-origin`.

The demos switch dark mode with `prefers-color-scheme` inside each rule, with literal colours and no variables ([button CSS](https://github.com/mui/base-ui/blob/v1.10.0/docs/src/app/(docs)/react/components/button/demos/hero/css-modules/index.module.css)). A search of demo CSS found no `data-theme`, `prefers-contrast` or `forced-colors`. The docs site has its own tokens: gray and accent steps mapped to `--color-content`, `--color-foreground`, `--color-border`, `--color-popup` ([index.css](https://github.com/mui/base-ui/blob/v1.10.0/docs/src/css/index.css)).

## Tokens

Demo values, not library tokens ([demos](https://github.com/mui/base-ui/tree/v1.10.0/docs/src/app/(docs)/react/components)).

| Role | Light | Dark |
| --- | --- | --- |
| Surface | white | oklch(14.5% 0 0) |
| Text, border, focus ring | oklch(14.5% 0 0) | white |
| Secondary text | oklch(43.9% 0 0) | oklch(70.8% 0 0) |
| Disabled | oklch(55.6% 0 0) | oklch(70.8% 0 0) |
| Hover, open trigger | oklch(97% 0 0) | oklch(26.9% 0 0) |
| Active | oklch(92.2% 0 0) | oklch(37.1% 0 0) |
| Highlighted menu row | inverted: dark fill, white text | white fill, dark text |
| Popup shadow | 0.25rem 0.25rem 0 rgb(0 0 0 / 12%) | none |
| Dialog backdrop | black at 0.2 | black at 0.5 |

Docs site only, light: `--color-background` hsl(0 0% 97.5%), `--color-foreground` hsl(0 0% 18%), `--color-border` black at 8%.

## Type, shape and density

- Demos: 14px text on 20px line, 16px bold dialog title, weights 400 and 700 ([dialog CSS](https://github.com/mui/base-ui/blob/v1.10.0/docs/src/app/(docs)/react/components/dialog/demos/hero/css-modules/index.module.css)).
- Controls are 32px tall with 12px side padding. Menu items have 8px vertical padding on a 16px line. Switch is 36 by 20px.
- Hero demos are square (`border-radius: 0`, circles excepted), with 1px full-contrast borders.
- Some demo CSS raises text to 16px under `@media (any-pointer: coarse)`.
- Docs fonts: Die Grotesk and Paper Mono, the mono scaled by 13.5/14 to match ([fonts](https://github.com/mui/base-ui/blob/v1.10.0/docs/src/css/fonts/index.css)). Docs spacing runs `--space-4` to `--space-48`; radius `--radius-2` upward ([index.css](https://github.com/mui/base-ui/blob/v1.10.0/docs/src/css/index.css)).

## Motion

Parts carry `data-starting-style` and `data-ending-style`, so CSS transitions handle enter and exit. The docs prefer transitions to keyframes because they can be reversed midway. A popup stays mounted until its exit animation ends ([animation](https://base-ui.com/react/handbook/animation.md)).

- Menu, dialog, tooltip: 100ms ease-out, opacity plus scale 0.98.
- Switch and tab indicator: 150ms. Meter and progress width: 500ms.
- Drawer: 450ms cubic-bezier(0.32, 0.72, 0, 1); release time scales with swipe strength.
- Toast: 0.5s cubic-bezier(0.22, 1, 0.36, 1).
- `data-instant` turns a transition off, as in the tooltip demo.
- Some demos remove transitions under `prefers-reduced-motion`; the menu, dialog and tooltip hero demos do not.

## Components

39 ([index](https://base-ui.com/llms.txt)). Notable here: Combobox, Autocomplete, Context Menu, Menubar, Toolbar, Drawer (swipe and snap points), Toast, Meter, Scroll Area, OTP Field, Preview Card, Field and Form. The index lists no table, tree or split pane.

## What makes it recognisable

The library has no look. The demos do: square corners, 1px near-black borders, neutrals with zero chroma, inverted highlight, and a hard offset shadow in light mode.

## Worth taking

1. Style state through attributes. Give the app's own Svelte controls one vocabulary (`data-highlighted`, `data-popup-open`, `data-disabled`, `data-pressed`) instead of per-component modifier classes.
2. Enter and exit with `@starting-style` or a matching attribute: 100ms, opacity and 0.98 scale, from the trigger's corner. Skip it when moving between neighbouring tooltips.
3. Keep `open trigger` as its own state with the hover fill, so a toolbar or row menu shows which item owns the popup.
4. Under `any-pointer: coarse`, set field text to 16px/24px in the phone layout.
5. Use a meter for CPU, disk and quota, and a progress bar for transfers and builds: separate meanings and accessible roles. A 4px progress track suits dense rows.
6. Stack host or agent notices as toasts that collapse behind the newest and expand on demand; suits the one-thing-needing-attention direction ([toast CSS](https://github.com/mui/base-ui/blob/v1.10.0/docs/src/app/(docs)/react/components/toast/demos/hero/css-modules/index.module.css)).
7. Read its keyboard behaviour as a checklist for menus and comboboxes: arrows, typeahead, Home, End, Esc ([accessibility](https://base-ui.com/react/overview/accessibility.md)).

## Avoid

- Copying the demo palette: it has no surface layers, accent or status scale for monitoring.
- Full-contrast borders on every element; in a ruled table or multi-pane view they would compete with data.
- Repeating literal colours with a dark override in every rule. Keep the app's variables.

## Licence

MIT, copyright Material-UI SAS ([LICENSE](https://github.com/mui/base-ui/blob/master/LICENSE)). Copied code must keep the copyright and permission notice. Do not assume this covers the docs fonts; their licence was not checked.

## Not found

- Official design tokens, type scale, density modes, high-contrast theme or design kit.
- Status colour rules. Demos use a few reds, greens and blues without stated roles.
- What the library source does with reduced motion (two mentions, not inspected).
- Contrast measurements and phone control heights.

## Sources

- https://base-ui.com/llms.txt
- https://base-ui.com/react/overview/about.md
- https://base-ui.com/react/overview/accessibility.md
- https://base-ui.com/react/handbook/styling.md
- https://base-ui.com/react/handbook/animation.md
- https://github.com/mui/base-ui/tree/v1.10.0
