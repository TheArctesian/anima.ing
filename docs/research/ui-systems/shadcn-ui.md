# shadcn/ui

Read on 2026-12-23 from `main`. Latest release: `shadcn@4.24.1`, 2026-12-04.

## What it is

A way to get React component source into your own project, not a package of components you import. A CLI copies files from a registry and you edit them. Behaviour comes from a headless base: Base UI (the default since July 2026), Radix or React Aria. Styling is Tailwind with CSS variables. A "style" sets the look, a "preset" packs style, colours, fonts, icons and radius into a short code.

## Theming

Colours are semantic variables in `:root`, overridden under `.dark`, and mapped to Tailwind utilities through `@theme inline`. Most come in pairs: a surface (`primary`) and the text on it (`primary-foreground`).

A theme has two layers. A base colour (Neutral, Stone, Zinc, Mauve, Olive, Mist, Taupe) supplies the full set. An accent theme (blue, teal and so on) is merged on top and overrides only primary, secondary, chart and sidebar-primary. Focus `ring` and `accent` stay grey. Here `accent` means the hover surface, not the brand colour.

`shadcn apply` switches preset in an existing project by reinstalling components. No high-contrast theme turned up.

## Tokens

Mist, the cool grey base, from `themes.ts` (all `oklch()`):

| Token | Light | Dark |
|---|---|---|
| background | 1 0 0 | 0.148 0.004 228.8 |
| foreground | 0.148 0.004 228.8 | 0.987 0.002 197.1 |
| card, popover | 1 0 0 | 0.218 0.008 223.9 |
| muted, secondary, accent | 0.963 0.002 197.1 | 0.275 0.011 216.9 |
| muted-foreground | 0.56 0.021 213.5 | 0.723 0.014 214.4 |
| primary | 0.218 0.008 223.9 | 0.925 0.005 214.3 |
| border | 0.925 0.005 214.3 | 1 0 0 / 10% |
| input | 0.925 0.005 214.3 | 1 0 0 / 15% |
| ring | 0.723 0.014 214.4 | 0.56 0.021 213.5 |
| sidebar | 0.987 0.002 197.1 | 0.218 0.008 223.9 |
| destructive | 0.577 0.245 27.325 | 0.704 0.191 22.216 |
| Teal overlay: primary | 0.511 0.096 186.391 | 0.437 0.078 188.216 |

The only status colour in this set is `destructive`; there is no success, warning or info token. The theming page shows coloured Neutral chart values, while `themes.ts` has greys. Trust the file.

## Type, shape and density

- Default config: Base UI, Rhea style, Neutral, Inter, Lucide icons. Presets also use Geist, Figtree and JetBrains Mono.
- `--radius` is `0.625rem`. `sm` to `4xl` are multiples of it: 0.6, 0.8, 1, 1.4, 1.8, 2.2, 2.6.

Heights below are Tailwind classes turned into pixels at the default 4px step.

| Style | Button (default/sm/xs) | Input | Control corners | Text |
|---|---|---|---|---|
| Vega | 36/32/24 | 36 | md | 14 |
| Nova | 32/28/24 | 32 | lg | 14 |
| Mira | 28/24/20 | 28 | md | 12 |
| Lyra | 32/28/24 | 32 | none | 12 |
| Rhea | 32/28/24 | 32 | 2xl | 14 |
| Sera | 40/36/28 | 40, underline only | none | 12, uppercase buttons |

Table heads are 40px with 8px cell padding in Vega, Nova, Lyra, Mira and Rhea, even the compact ones. Sera uses 48px and 12px. Rows have a bottom rule, a `muted` hover at half strength and a solid `muted` selected state.

Phone: the sidebar becomes a sheet below 768px (16rem desktop, 18rem sheet, 3rem icon rail, shortcut key `b`). Inputs use larger base text below `md`. I found no touch-size variant.

## Motion

Short and plain. Dialogs fade and zoom from 95% in 100ms. Across each style file read, `duration-100` dominates, with a few 150, 200 and 300ms. Most buttons move down 1px when pressed. I found no `motion-reduce` or `prefers-reduced` rule in the Rhea or Vega style files.

## Components

The Base UI folder has about 60 component files. Besides the usual controls: Sidebar, Command, Resizable, Table, Item, Field, Empty, Kbd, Input Group, Button Group, Spinner, Skeleton, Toast. New agent and chat parts: Message Scroller, Message, Bubble, Marker, Attachment, Questionnaire, Trace (agent step lines) and Code Block.

## What makes it recognisable

- Near-black primary buttons on grey neutrals, with colour kept for destructive actions and charts.
- Cards edged by a faint ring of the foreground colour, plus 14px medium-weight text.

## Worth taking

1. **Surface/foreground pairs.** Define each fill with its text colour (`--attention` with `--attention-foreground`), so light and dark cannot drift apart.
2. **Translucent dark borders.** White at 10% for rules and 15% for input edges works on any dark surface, including stacked panes.
3. **Compare Mist with the app's cool greys.** It tints only slightly (chroma up to about 0.02) and gives muted text a separate value per theme.
4. **One vocabulary, several densities.** Keep token and component names fixed and vary height, padding and text size. Mira's 28/24/20 ladder suits a multi-pane control room; 32px suits the ruled table. Set touch sizes separately.
5. **Item, Empty, Kbd and Trace as patterns.** Rebuild in Svelte: one row anatomy shared by machines, apps and agents, and a compact step line for supervising agents.

## Avoid

- Rhea's 18px control corners (1.8 times the radius) and 24px card cap. They clash with 2 and 4px; Lyra is the nearer reference.
- The missing status tokens. A fleet monitor needs its own online, warning, down and unknown.
- Copying its motion and sizing as is: add reduced-motion handling and phone hit areas.

## Licence

MIT, copyright 2023 shadcn. Code and token values may be copied and changed, including commercially, if the copyright and permission notice go with substantial portions. Fonts, icon sets and headless bases have their own licences, not checked here.

## Not found

- A separate design-system specification (spacing rationale, type scale, motion rules).
- High-contrast theme, contrast targets, success or warning tokens.
- Official Svelte support: this repository's components are React. Third-party ports were not researched.
- Rendered appearance was not inspected; this is from source.

## Sources

- https://ui.shadcn.com/docs/theming
- https://ui.shadcn.com/docs/changelog
- https://ui.shadcn.com/docs
- https://github.com/shadcn-ui/ui/releases/tag/shadcn%404.24.1
- https://github.com/shadcn-ui/ui/blob/main/apps/v4/registry/themes.ts
- https://github.com/shadcn-ui/ui/blob/main/apps/v4/registry/config.ts
- https://github.com/shadcn-ui/ui/tree/main/apps/v4/registry/styles
- https://github.com/shadcn-ui/ui/tree/main/apps/v4/registry/bases/base/ui
- https://github.com/shadcn-ui/ui/blob/main/apps/v4/registry/bases/base/ui/sidebar.tsx
- https://github.com/shadcn-ui/ui/blob/main/apps/v4/registry/bases/base/hooks/use-mobile.ts
- https://github.com/shadcn-ui/ui/blob/main/LICENSE.md
