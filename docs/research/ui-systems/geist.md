# Vercel Geist

Checked 2026-12-23.

## What it is

Vercel's design system: colours, type, "materials" (radius, fill, stroke, shadow), grid, icons and React components published as `@vercel/geistcn` [1]. A separate brand file, `design.md` 2.4.0, is for reports, marketing and decks, not product interfaces [2]. The `geist` font package is 1.10.0 (2026-12-10) [8].

Near-monochrome with hairlines.

## Theming

- Product tokens are `--ds-*`. Each holds an HSL triple (`--ds-gray-900-value`), wrapped with `hsla()`; some scales also ship OKLCH values [4]. P3 colour is used on supported displays [3].
- Ten scales (backgrounds, gray, gray-alpha, blue, red, amber, green, teal, purple, pink). Every step 100–1000 has a fixed job: 100–300 fill (rest, hover, active), 400–600 border (rest, hover, active), 700–800 strong fill, 900 secondary text, 1000 primary text [3].
- Dark is a class swap; the stylesheet also has `.invert-theme` for a locally inverted region [4]. The app control offers Light, System and Dark, backed by `next-themes` [6].
- The brand stylesheet uses `light-dark()` pairs instead [5]. Brand pages follow the system and show no switcher [2].

## Tokens

From the docs site's stylesheets [4], not the dashboard.

| Token | Light | Dark |
|---|---|---|
| `--ds-background-100` | `0 0% 100%` | `0 0% 4%` |
| `--ds-background-200` | `0 0% 98%` | `0 0% 0%` |
| `--ds-gray-100` | `0 0% 95%` | `0 0% 10%` |
| `--ds-gray-400` (border) | `0 0% 92%` | `0 0% 18%` |
| `--ds-gray-900` (secondary text) | `0 0% 30%` | `0 0% 63%` |
| `--ds-gray-1000` (text) | `0 0% 9%` | `0 0% 93%` |
| `--ds-gray-alpha-400` | `#00000014` | `#ffffff24` |
| `--ds-blue-900` | `211 100% 42%` | `210 100% 66%` |
| `--ds-teal-700` | `173 80% 36%` | same |
| `--ds-red-800` | `358 70% 52%` | `358 69% 52%` |
| `--ds-amber-700` | `39 100% 57%` | same |
| `--ds-focus-color` | blue-700 | blue-900 |
| `--ds-shadow-small` | `0 2px 2px #0000000a` | `0 1px 2px #00000029` |

Focus ring: 2px page-colour gap, then 2px focus colour [4].

The brand sheet differs (pure black dark background, own OKLCH greys) [2][5].

## Type, shape and density

- Geist Sans and Mono. Roles are named by job: Heading, Label (single lines), Copy (paragraphs), Button [7].
- Label 12/16, 13/16, 14/20; Copy 13/18, 14/20; Button 12/16 and 14/20 at medium weight. Headings are semibold: 16/24 (-0.32px), 24/32 (-0.96px), 32/40 (-1.28px) [4].
- Control heights 32, 36, 40px; base space 4px; gap 24px; page width 1200px; header 64px [4].
- Radius: 6px base, 12px for raised surfaces, menus and modals, 16px fullscreen [9]. The brand uses 6 and 8 [2].
- Elevation is a named ladder: base, small, medium, large on the page; tooltip, menu, modal, fullscreen above it [9]. Floating shadows start with a 1px ring (`#00000014` light, `#ffffff25` dark) [4].
- Phone: the brand sheet raises controls from 36 to 44px for touch [5]. Drawer is a bottom sheet for small screens only [10].

## Motion

Popover `.2s`, overlay `.3s` from scale `.96`, both on `cubic-bezier(.175,.885,.32,1.1)`, a slight overshoot. The general default is `.15s` `cubic-bezier(.4,0,.2,1)` [4]. The brand file says default to stillness, bans decorative pulsing status dots and requires reduced-motion support [2].

## Components

75 component pages in the docs navigation [1]. Relevant: Table, Entity (a descriptive row with one or two controls), Status Dot, Gauge, Command Menu, Context Card, Destructive Action Modal, Sheet and Drawer, Terminal, Middle Truncate, Relative Time Card. Their pages carry written usage and wording rules.

## What makes it recognisable

- One step number means one job in every colour scale.
- Black-and-white restraint: colour only for state, action or data, always with a second cue [2].

## Worth taking

1. **Step contract.** Define the grey and accent tokens as rest/hover/active fill, rest/hover/active border, two text levels [3]. Hover and pressed stop being chosen per component.
2. **Status Dot discipline** [11]. One fixed vocabulary per dot; motion only while something is in progress; no colour flicker on each poll; a text label when the dot stands alone; pair with elapsed time. Apply to machine, session and agent state.
3. **Table versus Entity** [12][13]. Use a table only when rows share a shape and compare; otherwise a row with at most two controls and an overflow menu. Show `—` for unknown, tabular figures, relative time up to 7 days. This suits the ruled-table direction.
4. **Destructive gate** [14][15]. Type the resource name, disable submit until it matches, focus Cancel on plain destructive dialogs, and reuse the button's verb in the toast. For removing a machine or application.
5. **Failures persist** [16]. A toast only acknowledges; a failed build or deploy also gets a lasting row with a recovery step and identifier. This feeds the "one thing needing attention" page.

## Avoid

- Title Case on headers, buttons and labels [12][15] is house style; adopt only deliberately.
- Grid guide lines are a Vercel signature [17] and add noise to dense panes (judgement).
- Very faint borders (92% on white) may not separate dense cells; test before copying (judgement).

## Licence

Geist fonts are SIL OFL 1.1 [8][18]; this covers the fonts only. No open-source licence was found for the components, token CSS or icons. Vercel's terms reserve rights not expressly granted and grant no trademark rights [19]. Treat code and stylesheets as not copyable; take ideas and write your own values.

## Not found

- A public source repository or licence for `@vercel/geistcn`; the npm registry returned "Not found".
- High-contrast or user themes; no `prefers-contrast` or `forced-colors` rules in the served CSS.
- Table row heights, a density mode, a system version or changelog.
- Whether the dashboard uses the same values as the docs site.

## Sources

1. https://vercel.com/geist/introduction.md
2. https://vercel.com/design.md
3. https://vercel.com/geist/colors.md
4. https://vercel.com/geist/colors (served stylesheets)
5. https://vercel.com/geist/vercel-brand.css
6. https://vercel.com/geist/theme-switcher.md
7. https://vercel.com/geist/typography.md
8. https://registry.npmjs.org/geist
9. https://vercel.com/geist/materials.md
10. https://vercel.com/geist/drawer.md
11. https://vercel.com/geist/status-dot.md
12. https://vercel.com/geist/table.md
13. https://vercel.com/geist/entity.md
14. https://vercel.com/geist/destructive-action-modal.md
15. https://vercel.com/geist/modal.md
16. https://vercel.com/geist/toast.md
17. https://vercel.com/geist/grid.md
18. https://raw.githubusercontent.com/vercel/geist-font/main/LICENSE.txt
19. https://vercel.com/legal/terms
