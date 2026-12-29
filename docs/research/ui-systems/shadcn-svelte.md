# shadcn-svelte

## What it is
A Svelte port of shadcn/ui. The CLI copies component source into your project, so you own it. CLI version 1.8.2 (2026-11-25); checked 2026-12-23. It is built on Bits UI, Tailwind v4 and tailwind-variants. The default look is flat greyscale.

## Theming
- Plain CSS custom properties. `:root` is light, `.dark` overrides the same names, and `@theme inline` maps them to Tailwind utilities ([theming](https://www.shadcn-svelte.com/docs/theming)).
- Tokens pair a surface with its text colour: `primary` and `primary-foreground`.
- `mode-watcher` toggles the `.dark` class ([dark mode](https://www.shadcn-svelte.com/docs/dark-mode/svelte)).
- Seven grey "base colors" (Neutral, Stone, Zinc, Mauve, Olive, Mist, Taupe) are separate from accent themes such as teal or blue ([preset.ts](https://github.com/huntabyte/shadcn-svelte/blob/main/packages/cli/src/preset/preset.ts)).
- Eight "styles" (Vega, Nova, Maia, Lyra, Mira, Luma, Sera, Rhea) change geometry and density, not just colour. Each style file defines the components' `cn-*` classes ([styles](https://github.com/huntabyte/shadcn-svelte/tree/main/docs/src/lib/registry/styles)).
- No high-contrast theme seen.

## Tokens
Neutral is the default; Mist is the cool grey nearest blue-green ([mist.json](https://github.com/huntabyte/shadcn-svelte/blob/main/docs/static/registry/colors/mist.json)). All values are `oklch()`.

| Token | Neutral light | Neutral dark | Mist light | Mist dark |
|---|---|---|---|---|
| background | 1 0 0 | 0.145 0 0 | 1 0 0 | 0.148 0.004 228.8 |
| foreground | 0.145 0 0 | 0.985 0 0 | 0.148 0.004 228.8 | 0.987 0.002 197.1 |
| card, popover | 1 0 0 | 0.205 0 0 | 1 0 0 | 0.218 0.008 223.9 |
| primary | 0.205 0 0 | 0.922 0 0 | 0.218 0.008 223.9 | 0.925 0.005 214.3 |
| muted, secondary, accent | 0.97 0 0 | 0.269 0 0 | 0.963 0.002 197.1 | 0.275 0.011 216.9 |
| muted-foreground | 0.556 0 0 | 0.708 0 0 | 0.56 0.021 213.5 | 0.723 0.014 214.4 |
| border | 0.922 0 0 | 1 0 0 / 10% | 0.925 0.005 214.3 | 1 0 0 / 10% |
| input | 0.922 0 0 | 1 0 0 / 15% | 0.925 0.005 214.3 | 1 0 0 / 15% |
| ring | 0.708 0 0 | 0.556 0 0 | 0.723 0.014 214.4 | 0.56 0.021 213.5 |
| destructive | 0.577 0.245 27.325 | 0.704 0.191 22.216 | same | same |

Also `chart-1..5` and eight `sidebar-*` tokens. The default set has no success, warning or info; the docs show how to add `warning`.

## Type, shape and density
- Radius: `--radius: 0.625rem`, with steps at 0.6, 0.8, 1, 1.4, 1.8, 2.2 and 2.6 times it. Preset choices include 0, 0.45, 0.5, 0.625 and 0.875rem. Lyra and Sera use square corners.
- Fonts: presets include IBM Plex Sans.
- Sizes below are pixels at Tailwind's default 4px step ([style files](https://github.com/huntabyte/shadcn-svelte/tree/main/docs/src/lib/registry/styles)).

| Style | Button default / sm / xs | Input | Body text | Card padding | Menu item |
|---|---|---|---|---|---|
| Vega | 36 / 32 / 24 | 36 | 14 | 24 | about 32 |
| Nova | 32 / 28 / 24 | 32 | 14 | 16 | about 28 |
| Lyra | 32 / 28 / 24 | 32 | 12 | 16 | 12px text, 8px padding |
| Mira | 28 / 24 / 20 | 28 | 12 | 16 | minimum 28 |

- Elevation: cards use a 1px ring of `foreground` at 10%; Vega adds `shadow-xs`, menus use `shadow-md`.
- Tables: 40px header and 8px cell padding in all four styles above, so table density does not follow the style.
- Phone: below 768px the sidebar becomes a sheet ([sidebar](https://github.com/huntabyte/shadcn-svelte/blob/main/docs/src/lib/registry/ui/sidebar/sidebar.svelte)). Widths are 16rem, 18rem on mobile and 3rem as icons; the shortcut key is `b` ([constants](https://github.com/huntabyte/shadcn-svelte/blob/main/docs/src/lib/registry/ui/sidebar/constants.ts)). Vega, Nova and Lyra inputs use larger text below `md`.

## Motion
- Menus, dialogs and tooltips fade and zoom from 95%; menus and dialogs take 100ms. Sheets take 200ms with ease-in-out.
- Reduced motion: the shared [tailwind.css](https://github.com/huntabyte/shadcn-svelte/blob/main/packages/cli/src/tailwind.css) turns off the shimmer effect. The style files I checked have no reduced-motion rules, so do not assume overlays respect the setting.

## Components
The docs hold about 66 component pages. Relevant: Sidebar, Table, Data Table, Resizable, Command, Sheet, Drawer, Context Menu, Item, Field, Input Group, Button Group, Empty, Spinner, Kbd, Chart. Newest include Trace and Code Block ([changelog](https://www.shadcn-svelte.com/docs/changelog)).

## What makes it recognisable
Near-black primary buttons, hairline borders, grey hover fills and swappable geometry.

## Worth taking
1. **Surface and text pairs.** Name each fill with its text token (`--warn` and `--warn-fg`), so light and dark contrast is set in one place.
2. **A density layer apart from colour.** Keep sizes in component-level variables and switch sets for the quiet table (32px controls) or the control room (28px, 12px text). Rhea, their compact style, resizes components and does not rescale the spacing unit.
3. **Mist as a calibration ramp.** Chroma 0.002 to 0.021 at hue 197 to 229 gives a restrained cool grey. Compare the app's greys with it.
4. **Translucent borders in dark.** White at 10% for rules and 15% for input edges works across several surface levels.
5. **Trace and Marker for agent supervision.** Study them for a run timeline and inline status events in the "needs attention" view.
6. **Phone rail becomes a sheet** at one breakpoint, with the same content.

## Avoid
- The missing status colours: a fleet monitor needs success, warning and offline tokens of its own.
- Using `accent` for the brand colour; here it is a grey hover fill.
- Copying their motion without adding a reduced-motion rule.

## Licence
[MIT](https://github.com/huntabyte/shadcn-svelte/blob/main/LICENSE.md), copyright Hunter Johnston, CokaKoala and shadcn. Copying is allowed; keep the notice with copies or substantial portions. Font and icon licences were not checked.

## Not found
- A published contrast or accessibility target, or a high-contrast theme.
- Touch target guidance for the components. The docs site has a coarse-pointer hit-area utility, but I did not check where it is used.
- Maia, Luma, Sera and Rhea sizes.

## Sources
- https://www.shadcn-svelte.com/docs/theming
- https://www.shadcn-svelte.com/docs/changelog
- https://www.shadcn-svelte.com/docs/dark-mode/svelte
- https://github.com/huntabyte/shadcn-svelte (files linked above)
