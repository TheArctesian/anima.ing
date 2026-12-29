# Skeleton (skeleton.dev)

Checked 2026-12-23. Version 5.0.7, released 2026-12-01.

## What it is

An MIT-licensed design system on Tailwind CSS 4. It has two layers: a framework-free CSS package (themes, tokens, utility classes such as `btn`, `card`, `table`) and component packages for Svelte and React built on Zag.js state machines. Component CSS is shared, keyed on `data-scope` and `data-part`.

## Theming

- A theme is one CSS file of custom properties under `[data-theme="name"]`. Import any number; set `data-theme` on `<html>` to switch. 24 presets ship, and a web generator writes custom ones.
- Layers: a monochrome default, theme overrides, then derived "pairings" and type scale.
- A pairing such as `surface-200-800` is `light-dark(shade 200, shade 800)`. Each has a matching `contrast` (text) pairing.
- `color-scheme` follows the dark variant: OS setting by default, or a `.dark` class or `data-mode` attribute. Any subtree can flip scheme.
- Themes set colour, type per role (base, heading, anchor and its states), spacing unit, text scale, two radii, border, ring and outline widths, and corner shape.
- A `brand` alias picks any palette and shade, separately for light and dark.
- No high-contrast theme or `prefers-contrast` / `forced-colors` rule turned up in the CSS.

## Tokens

Seven palettes (primary, secondary, tertiary, success, warning, error, surface), 11 shades each (50 to 950), in OKLCH. Default values:

| Use | Token | Light | Dark |
|---|---|---|---|
| Page background | `--color-root-bg-*` (surface 50 / 950) | `oklch(0.985 0 0)` | `oklch(0.145 0 0)` |
| Body text | surface 950 / 50 | `oklch(0.145 0 0)` | `oklch(0.985 0 0)` |
| Panel, table foot | `surface-100-900` | `oklch(0.97 0 0)` | `oklch(0.205 0 0)` |
| Soft divider | `surface-200-800` | `oklch(0.922 0 0)` | `oklch(0.269 0 0)` |
| Table rule, input ring | `surface-300-700` | `oklch(0.87 0 0)` | `oklch(0.371 0 0)` |
| Secondary label | `surface-700-300` | `oklch(0.371 0 0)` | `oklch(0.87 0 0)` |
| Brand | primary 500 | `oklch(0.556 0 0)` | same |
| Link | primary 500 / 400 | `oklch(0.556 0 0)` | `oklch(0.708 0 0)` |

Default status colours are greys too; only themes add hue. Cerberus 500 steps: success `oklch(0.83 0.13 174.96)`, warning `oklch(0.82 0.14 76.72)`, error `oklch(0.64 0.22 28.71)`, primary `oklch(0.57 0.21 258.29)`.

"Presets" are filled, tonal (10% text colour or 25% brand over transparent) and outlined (1px).

## Type, shape and density

- Default face `system-ui`. Tailwind's size steps are each multiplied by `--text-scaling` (1; 1.067 in Terminus, Wintry and others).
- Headings are bold and step up one size at the `md` breakpoint.
- `--radius-base` (controls) and `--radius-container` (cards): 0.25rem by default, 0.5/0.5rem in Cerberus, 0.375/0.75rem in several others. Cerberus uses squircle corners.
- `--spacing` is 0.25rem and themeable.
- Control size is one variable: line height is the font size, block padding is `(size - 2px) / 2`. My arithmetic: buttons and inputs are 22px (xs), 26px (sm) and 30px (base).
- Tables: 14px text, 8px cell padding, so about 37px rows; 1px row rules, regular-weight muted headers, optional zebra.
- Navigation has three layouts: bar, rail (100px) and sidebar (280px). No coarse-pointer resizing was found.

## Motion

Little, with no duration scale. Buttons use Tailwind's default transition. Switch thumb 100ms; progress and navigation width 200ms; dialog fade 250ms; toast 400ms with `cubic-bezier(0.21, 1.02, 0.73, 1)`; indeterminate progress 1.5s. Of the core and shared CSS scanned, only the marquee file mentions reduced motion or the other accessibility media queries.

## Components

32 framework component pages: Accordion, App Bar, Avatar, Carousel, Collapsible, Combobox, Date Picker, Dialog, File Upload, Floating Panel, Listbox, Locale Provider, Marquee, Menu, Navigation, Pagination, Popover, Portal, two Progress (circular, linear), QR Code, Rating Group, Segmented Control, Slider, Steps, Switch, Tabs, Tags Input, Toast, Toggle Group, Tooltip, Tree View. Ten CSS-only groups include buttons, cards, dialogs, forms and tables. No data grid, split pane or command palette is listed.

## What makes it recognisable

Paired shade names (`200-800`) everywhere, and one attribute swaps the whole look, down to corner shape.

## Worth taking

1. **Paired surface tokens with `light-dark()`.** Define each neutral role once, for example `--line: light-dark(var(--n-200), var(--n-800))`, and set only `color-scheme` per mode. This removes a duplicated dark block and lets a console panel stay dark in a light window.
2. **Fill and on-fill pairs.** Give every status and accent fill a matching text token, so amber takes dark text and a deep fill takes light text.
3. **One size variable per control.** Derive font and padding from `--control-size`, then raise it under `(pointer: coarse)` for the phone. (Our addition.)
4. **Separate control and container radius tokens.** Map them to 2px and 4px.
5. **Hairline table recipe** for the quiet-table direction: rules under rows only, unbolded muted headers, a tinted footer for totals.
6. **Navigation as one list with bar, rail and sidebar layouts,** so phone, narrow window and desktop share destinations.

## Avoid

- Eleven shades times seven palettes, plus contrast and pairing variants: far more tokens than one accent needs.
- Hover by `filter: brightness()`, which shifts text along with fill and cannot be tuned per colour.
- Focus on inputs shown only by a 1px ring changing colour. Use a clear `:focus-visible` outline.

## Licence

MIT, copyright Skeleton Labs, LLC. Code and theme values may be copied or adapted if the copyright and permission notice travels with substantial portions.

## Not found

- Any published contrast targets or test results, beyond the docs calling the palette accessible.
- High-contrast support; phone touch-target guidance.
- Run-time reduced-motion behaviour (Zag.js not checked).
- Nothing was rendered; sizes are computed from source.

## Sources

- https://www.skeleton.dev/docs/svelte/get-started/introduction
- https://github.com/skeletonlabs/skeleton/releases
- https://github.com/skeletonlabs/skeleton/blob/main/LICENSE
- https://github.com/skeletonlabs/skeleton/blob/main/packages/skeleton/src/base/theme.css
- https://github.com/skeletonlabs/skeleton/blob/main/packages/skeleton/src/base/globals.css
- https://github.com/skeletonlabs/skeleton/tree/main/packages/skeleton/src/themes
- https://github.com/skeletonlabs/skeleton/tree/main/packages/skeleton/src/utilities
- https://github.com/skeletonlabs/skeleton/tree/main/packages/skeleton-common/src/components
- https://github.com/skeletonlabs/skeleton/blob/main/packages/skeleton-svelte/package.json
- https://github.com/skeletonlabs/skeleton/tree/main/sites/skeleton.dev/src/content/docs/design
- https://github.com/skeletonlabs/skeleton/blob/main/sites/skeleton.dev/src/content/docs/guides/mode.mdx
