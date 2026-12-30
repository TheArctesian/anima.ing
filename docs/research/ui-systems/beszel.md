# Beszel: theming, components and design system

Read on 2026-12-23 from release v0.21.2 (2026-11-12). Paths are under `internal/site/`. Unreleased UI files on `main` are not described.

## What it is

A lightweight self-hosted server monitor: a PocketBase web hub plus per-machine agents, showing history, disk health and alerts ([guide](https://beszel.dev/guide/what-is-beszel)). The interface is React 19, Tailwind 4 and shadcn-style components on Radix, with TanStack Table, Recharts, cmdk, Lucide icons and Lingui ([package.json](https://github.com/henrygd/beszel/blob/v0.21.2/internal/site/package.json), [components.json](https://github.com/henrygd/beszel/blob/v0.21.2/internal/site/components.json)).

## Theming

One file, [`src/index.css`](https://github.com/henrygd/beszel/blob/v0.21.2/internal/site/src/index.css). `:root` holds light values, `.dark` overrides them, and `@theme inline` maps each variable to a Tailwind colour. It has one layer of semantic names (shadcn's) and one custom ramp, green.

The [theme provider](https://github.com/henrygd/beszel/blob/v0.21.2/internal/site/src/components/theme-provider.tsx) offers light, dark and system, stores the choice in `localStorage` (`ui-theme`), follows OS changes live and sets a class on `<html>`. One header button cycles the three. No high-contrast theme, accent picker or user theme was found. Users can adjust layout width (1000 to 2000 px), meter warning and critical thresholds, and units ([settings](https://github.com/henrygd/beszel/blob/v0.21.2/internal/site/src/components/routes/settings/general.tsx)).

## Tokens

All from `index.css`; values are `hsl()` arguments.

| Token | Light | Dark |
|---|---|---|
| `--background` | 30 8% 98% | 220 5.5% 9% |
| `--foreground` | 30 0% 10% | 220 2% 97% |
| `--card` | 30 0% 100% | 220 5.5% 10.5% |
| `--primary` | 240 5.88% 10% | 220 2% 96% |
| `--muted` | 26 6% 94% | 220 6% 16% |
| `--muted-foreground` | 24 2.79% 35.1% | 220 4% 67% |
| `--accent` (hover fill) | 20 23.08% 94% | 220 5% 15.5% |
| `--border` | 30 8.11% 85.49% | 220 3% 17% |
| `--input` | 30 4.29% 72.55% | 220 4% 22% |
| `--ring` | 30 3.97% 49.41% | 220 4% 80% |
| `--destructive` | 0 66% 53% | 0 62% 46% |
| `--table-header` | 225 6% 97% | 220 6% 13% |
| `--chart-saturation` / `--chart-lightness` | 65% / 50% | 60% / 55% |
| `--radius` | 0.8rem | 0.8rem |

Light neutrals are mostly warm, dark ones cool. There is no brand accent. Status colours are up `green-500` (`hsl(140 50% 48%)`), warning `yellow-500`, down `red-500` and paused `primary/40` ([columns](https://github.com/henrygd/beszel/blob/v0.21.2/internal/site/src/components/systems-table/systems-table-columns.tsx)). Series colours are generated: a computed hue with the theme's saturation and lightness ([chart hooks](https://github.com/henrygd/beszel/blob/v0.21.2/internal/site/src/components/charts/hooks.ts)).

## Type, shape and density

- Inter Variable, plus a flag emoji font. Body and table text is `text-sm`; card titles are 1.4rem, 1.5rem from `sm`. Numbers use `tabular-nums`.
- Radius is 0.8rem at large, minus 2 px and 4 px for medium and small. Badges are pills. Cards have a 60% border and `shadow-xs` ([card](https://github.com/henrygd/beszel/blob/v0.21.2/internal/site/src/components/ui/card.tsx)).
- Buttons are `h-9`, `h-10` (default) and `h-11`; inputs `h-10` ([button](https://github.com/henrygd/beszel/blob/v0.21.2/internal/site/src/components/ui/button.tsx)). Table headers are `h-12`. System rows are 60 px, or 56 px above ten systems ([table](https://github.com/henrygd/beszel/blob/v0.21.2/internal/site/src/components/systems-table/systems-table.tsx)).
- Phone: with no saved choice, under 1024 px and under 200 systems gives a card grid instead of the table. The navbar folds into a menu below `md` ([navbar](https://github.com/henrygd/beszel/blob/v0.21.2/internal/site/src/components/navbar.tsx)).

## Motion

Little. Sheets open in 400 ms and close in 300 ms, ease-in-out ([sheet](https://github.com/henrygd/beszel/blob/v0.21.2/internal/site/src/components/ui/sheet.tsx)). The theme icon spins in over 200 ms. Some chart series animate for 150 ms ease-out; others not at all. Loading is mostly a spinner. No reduced-motion handling turned up in a code search.

## Components

28 `.tsx` files in [`components/ui`](https://github.com/henrygd/beszel/tree/v0.21.2/internal/site/src/components/ui): the usual shadcn set plus input-copy, input-tags, OTP and pagination. Product pieces: systems, containers, systemd and network-monitor tables, chart cards, inline meters, command palette (Cmd/Ctrl+K), alert banner with sheet, detail sheets and a log viewer.

## What makes it recognisable

- A centred column of rounded cards under a floating, bordered nav bar.
- A systems table where each metric is a number beside a short bar, green, yellow or red by threshold.

## Worth taking

1. **One column definition, two layouts.** The phone card is built from the table's columns, as icon, label, value rows. Define each metric once (label, icon, formatter, state) in Svelte and render the ruled table and phone card from it.
2. **Inline meter with user thresholds.** Number first, then a 1em bar; defaults 65 and 90. Give the quiet table and dense view one meter component with adjustable thresholds. Colour only warn and critical, unlike Beszel, so trouble stands out.
3. **Many disks in one cell.** The root disk is the bar; dots inside it show the states present among other disks, and a tooltip lists them. This keeps rows one line high for NAS boxes; on touch, use a tap popover.
4. **Attention banner.** One alert is named outright; several become a count that opens a sheet. A dismissal lasts until a new alert fires. Use this for the single-item page, including agents waiting on the user.
5. **Chart colour as hue plus theme-set saturation and lightness.** Any number of series stays consistent in light and dark with two tokens per theme. Check neighbouring hues.

## Avoid

- State shown by colour alone in the dots. Add shape or text.
- The roomy defaults (40 px controls, 56 to 60 px rows, 12.8 px corners) for a dense or ruled design.
- Several state colours lit on every healthy row, which makes a calm fleet look busy.

## Licence

MIT, copyright 2024 henrygd ([LICENSE](https://github.com/henrygd/beszel/blob/v0.21.2/LICENSE)). Code may be copied if the copyright and permission notice go with it. The bundled flag graphics are CC BY 4.0 (noted in `index.css`). Name and logo rights were not checked.

## Not found

- Design guidelines, design file or contrast targets.
- Contrast ratios or rendered screens (source reading only).
- Resolved values of Tailwind's default yellow-500 and red-500.

## Sources

- https://beszel.dev/guide/what-is-beszel
- https://github.com/henrygd/beszel/releases
- https://github.com/henrygd/beszel/tree/v0.21.2/internal/site (files linked above)
