# Ark UI and Zag

Checked 2026-12-23.

## What it is

Zag is a set of framework-neutral state machines for interactive components; Ark UI is the headless component layer on top, for React, Solid, Vue and Svelte. Neither ships a look. Current releases: `@ark-ui/svelte` 5.25.4 (2026-12-10) and Zag 1.49.5 (2026-12-18). The Svelte package requires Svelte 5.29 or later. Park UI is a separate styled kit built on Ark with Panda CSS.

## Theming

There is no theme system, token set or light/dark switch in the library. The contract is DOM hooks that any stylesheet can target ([styling guide](https://ark-ui.com/docs/guides/styling)):

- `data-scope` names the component, `data-part` the element, `data-state` and flags such as `data-highlighted`, `data-dragging` or `data-disabled` the state.
- Components publish measured values as CSS variables: `--height`, `--width`, `--layer-index`, `--z-index`, `--nested-layer-count`, `--reference-width`, `--available-height`, `--transform-origin`.
- Plain CSS, classes, Tailwind and Panda slot recipes (via exported anatomy objects) all work.

The repository's example styles do define a small theme in [theme.css](https://github.com/chakra-ui/ark/blob/main/.storybook/modules/theme.css): semantic variables on `:root`, overridden under `.dark`. It is demo styling, not part of the package. The documentation website has its own light and dark theme as well, in website/src/theme/semantic-tokens/colors.ts. High contrast and user themes are not provided.

## Tokens

Values from the example theme only.

| Token (`--demo-…`) | Light | Dark |
|---|---|---|
| neutral-fg | #21201c | #eeeeec |
| neutral-fg-muted | #61605b | #a9a9a3 |
| neutral-subtle (hover) | #f1f0ef | #222221 |
| neutral-muted | #e2e1de | #31312e |
| neutral-solid | #8d8d86 | #6f6d66 |
| border-muted | #f9f9f8 | #191918 |
| border | #e9e8e6 | #2a2a28 |
| border-emphasized | #dad9d6 | #3b3a37 |
| bg-popover | white | #111110 |
| coral-solid (accent) | #eb5e41 | #eb5e41 |
| coral-fg | #c9453b | #f47a5c |
| coral-focus-ring | #ffb2a8 | #e2503f |
| error | #ff4444 | #ff4444 |
| backdrop | rgb(0 0 0 / 0.4) | rgb(0 0 0 / 0.7) |

The neutrals are labelled as Park UI's "Sand". Shadows run `--demo-shadow-xs` to `-2xl`, with higher opacity in dark.

## Type, shape and density

All from the example CSS ([modules](https://github.com/chakra-ui/ark/tree/main/.storybook/modules)):

- Font: Wix Madefor Text with system fallback. Controls and rows 0.875rem/1.25rem, weight 500 on buttons; tooltip 0.75rem.
- Radius: 0.25rem items and tooltips, 0.375rem controls and menus, 0.5rem toasts and toolbars.
- Buttons at least 2.5rem high; toolbar buttons 2.25rem; menu and listbox rows at least 2rem; popup padding 0.25rem.
- Borders are 1px; focus is a 2px outline, inset on rows and controls.
- Tree indentation is computed from a `--depth` variable: 1rem per level plus half an icon.
- No phone density rules were seen.

## Motion

CSS keyframes keyed on `data-state`; Ark delays unmounting until the exit animation ends ([animation guide](https://ark-ui.com/docs/guides/animation)). In the examples:

- Tooltip, dialog: 0.15s ease-out in, 0.1s ease-in out.
- Buttons: 150ms colour transitions.
- Collapsible: 250ms from `--height`; indicator rotates in 200ms ([docs](https://ark-ui.com/docs/components/collapsible)).
- Toast: 400ms, `cubic-bezier(0.21, 1.02, 0.73, 1)`.

Reduced motion: among the example style modules only `marquee.module.css` mentions `prefers-reduced-motion`, and a code search of Zag's machine sources returned no match. Plan to handle it yourself.

## Components

Ark's Svelte source has 63 component folders, some of them utilities (portal, presence, factory, format); Zag has 51 machines. Notable here:

- **Splitter**: collapsible panels with `collapsedSize`, min/max, keyboard resize, `setSizes`/`collapsePanel`, nested grids with a shared registry so a corner drags both axes ([docs](https://ark-ui.com/docs/components/splitter)).
- **Tree view**: typeahead, multi-select, lazy loading, virtualisation, checkboxes, F2 rename ([docs](https://ark-ui.com/docs/components/tree-view)).
- **Toast**: a store callable from anywhere; pauses on hover, focus or idle page; `max` with a priority queue 1 to 8; Alt+T focuses the region ([docs](https://zagjs.com/components/svelte/toast)).
- Also menu, combobox, listbox, dialog, drawer, floating panel, tabs, segment group, steps, tour.

No data table component appears in either source list.

## What makes it recognisable

The `data-scope` / `data-part` anatomy, and behaviour fully separated from appearance. Visually it has no identity of its own.

## Worth taking

1. **Use Zag or Ark for the hard widgets only**: splitter, menu, combobox, dialog, tree, toast. Keep your own buttons, tables and tokens. This adds a dependency but replaces hand-written focus and keyboard code.
2. **Adopt the part/state attribute convention** in your own Svelte components (`data-part`, `data-state`, presence flags). Stylesheets for all three directions can then share the markup.
3. **Splitter for the control room**: collapsible panes collapsing to a fixed strip, keyboard resize, and collapse driven by viewport width, so one layout serves desktop and narrow windows. Its 1px line with a wider hit area and accent on focus or drag suits a ruled look.
4. **Toast queue rules for fleet events**: cap visible notices, rank by priority, pause when the page is idle, give the region a hotkey. A burst of failures from many machines then does not bury the one that matters.

## Avoid

- Expecting a design system: colours, scale, dark mode and reduced motion are all your work.
- The example disabled style (0.5 opacity plus full grayscale) and solid green or red toast fills with hard-coded hex; both sit badly in a quiet grey interface.
- The example sizes (2.5rem buttons, 2rem rows) as a dense desktop default.

## Licence

Ark UI and Zag are MIT (Chakra Systems Inc. 2024; Chakra UI 2021); Park UI is MIT. Copying code, including example CSS, is allowed if the copyright and licence notice travels with substantial portions.

## Not found

- Any official tokens, type scale or high-contrast theme.
- Keyframe definitions for `scale-fade-in` and `fade-in` (start scale unknown).
- Park UI's theming options: its site did not load.
- Full Zag splitter keyboard map and phone guidance.
- The `ark-ui.com/docs/overview/introduction` URL returned 404.

## Sources

- https://ark-ui.com/docs/guides/styling
- https://ark-ui.com/docs/guides/animation
- https://ark-ui.com/docs/components/splitter
- https://ark-ui.com/docs/components/collapsible
- https://ark-ui.com/docs/components/tree-view
- https://zagjs.com/overview/introduction
- https://zagjs.com/components/react/splitter
- https://zagjs.com/components/svelte/toast
- https://github.com/chakra-ui/ark (LICENSE, releases, `packages/svelte`, `.storybook/modules`)
- https://github.com/chakra-ui/zag (LICENSE, releases, `packages/machines`)
- https://github.com/cschroeter/park-ui (README)
