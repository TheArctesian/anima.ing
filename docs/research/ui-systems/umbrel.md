# Umbrel (umbrelOS): theming and design system

## What it is

A home server OS with a browser desktop: app icons, widgets, a dock and large windows over a wallpaper. Read from tag 2.1.1 (18 Dec 2026); the big redesign came in 2.0 (22 Sep 2026). The UI is React 19, Tailwind 4 (with a v3-style config), Radix primitives, shadcn scaffolding, class-variance-authority and `motion`. The look is dark frosted glass with white text at varying opacity.

## Theming

- **The wallpaper is the theme.** Each of 25 built-in wallpapers carries a hand-set `brandColorHsl`; the default is `23`. Choosing one sets `--color-brand`, `--color-brand-lighter`, `--color-brand-lightest`, six `--settings-tone-*` steps (same hue, lightness 62, 48, 34, 20, 10, 2%) and the browser `theme-color` (same hue at 12%).
- **Dark only.** `color` is white and I found no light tokens in the global CSS or Tailwind config.
- **High contrast:** `data-increase-contrast` on `<html>` follows `prefers-contrast` until the user chooses. Glass turns solid, text collapses to three strengths aiming at 7:1, lines go to 40% white.
- **Text size:** `--text-boost` adds 0 to 4px to every named size. Added, not multiplied, so small text gains most.
- Both settings are stored per browser; the wallpaper is stored with the account.
- **Surfaces** are named material roles (context menu, dropdown, popover, modal, toast) driven by `--material-*` variables, with a separate `--window-*` set. `prefers-reduced-transparency` makes them 90% opaque.

## Tokens

There is no light theme.

| Token | Dark value |
|---|---|
| `--color-brand` | per wallpaper, e.g. `259 100% 59%` (1), `174 75% 32%` (25) |
| `destructive` / `destructive2` | `#E03E3E` / `#E22C2C` |
| `success` / `success-light` | `#299E16` / `#51CB41` |
| `dialog-content` | `#1E1E1E` |
| `--color-match` / ink | `50 100% 52%` / `50 100% 6%` |
| `--focus-ring` | `rgb(255 255 255 / 0.25)`; `#fff` in high contrast |
| `--material-tint-opacity` / `blur` | `0.4` / `20px` |
| `--material-border-width` / opacity | `0.5px` / `0.1` |
| `--window-background-tint-opacity` / `blur` | `0.7` / `40px` |

## Type, shape and density

- Inter (variable), self-hosted; system mono stack. Named sizes 9, 10, 11, 12, 13, 14, 15, 16, 17, 19, 24, 28, 32, 36, 48, 56px.
- Radii: menu, dropdown and popover 20px; menu item 16px; toast 18px; modal 24px; window 40px (24px under 1024px wide). Buttons are mostly pills; cards 12px.
- Button heights 25, 30, 36, 40, 50px; dialog buttons 42px minimum and full width on phones. Inputs 48 or 36px. Switch 36 by 20px.
- Dock icons 50px growing to 80px; on narrow screens 48 to 60px.
- Breakpoints 640, 768, 1024, 1280, 1400px; a `low` variant under 500px tall. Below 1024px dialogs become drawers.
- Elevation comes from inset white top highlights plus soft black drop shadows.

## Motion

- Menus fade, zoom from 95% and slide from their side; with reduced motion they only fade.
- Shared layout morph: 0.35s, `cubic-bezier(0.32, 0.72, 0, 1)`.
- Home enters in 320ms, the dock in 420ms, both `cubic-bezier(0.23, 1, 0.32, 1)`.
- Dock magnification spring: mass 0.1, stiffness 150, damping 10.
- Buttons scale to 0.97 when pressed. Window open and close run through a script driver so they can be reversed mid-flight.

## Components

70 non-test `.tsx` files in `components/ui`. Notable: `Glass` (an edge-refracting lens in Chromium, plain blur elsewhere), drawer-or-dialog, detent sheet, segmented control, progress ring, arc, animated number, copyable field, connection-lost screen, searchable picker, immersive dialog. Command search (Cmd+K) is a large custom surface.

## What makes it recognisable

The photographic wallpaper showing through everything, with the accent taken from it; and the macOS-like dock and home grid with pill controls.

## Worth taking

1. **Text size as an offset.** Define each size as `calc(Npx + var(--text-boost))` and offer a few steps. Dense tables get readable without headings ballooning.
2. **One contrast attribute that rewrites tokens.** Follow `prefers-contrast` until overridden; three text levels, solid surfaces, visible lines, solid focus ring. In a token-based app this is one `[data-contrast]` block.
3. **A search-match colour separate from the accent.** Add `--match` and `--match-ink` for hits in logs, terminals, transcripts and fleet filters, so a hit never looks like a control.
4. **Surface roles.** Name menu, popover, dialog and toast tokens, and let one context override its own (their toasts and App Store dialogs do). Keep 2 and 4px; skip the glass.
5. **One dialog button rule.** Primary first in markup; stacked on top on phones, reversed to the trailing edge on desktop; keyboard focus lands on it first.
6. **One breakpoint reading for CSS and script**, with a short-height variant for phones on their side. This matters for remote sessions with a keyboard up.
7. **Stop drawing what is covered.** They pause the wallpaper video under windows. Do the same for session previews and live meters behind a full-screen session.

## Avoid

- White-with-opacity utilities instead of semantic tokens: their high-contrast file has to list every strength by name.
- Glass and refraction: the code carries many browser and GPU workarounds, including turning glass off over the map.
- An accent that changes with decoration: wallpaper hues include reds and greens close to destructive and success, so a primary button can read as a status.

## Licence

PolyForm Noncommercial 1.0.0 (`LICENSE.md`). Do not copy code, styles, wallpapers or icons into a commercial product; take ideas only. Third-party fonts have their own licences (OFL).

## Not found

- A design site or written guidelines (not searched beyond the repository).
- Warning or info status tokens in the Tailwind config.
- Table row heights and a stated spacing step.
- The iPhone and Mac apps' tokens, and umbrel.com's marketing values: not examined.
- The running interface: nothing was run or viewed; all of this is from source.

## Sources

- https://github.com/getumbrel/umbrel/releases/tag/2.1.1 and `/2.0.0`
- Under `https://github.com/getumbrel/umbrel/blob/2.1.1/`: `LICENSE.md`; `packages/umbreld/source/modules/user/wallpapers.ts`; and in `packages/ui/`: `package.json`, `tailwind.config.ts`, `src/index.css`, `src/increase-contrast.css`, `src/hooks/use-accessibility.ts`, `src/providers/wallpaper.tsx`, `src/components/ui/`, `src/modules/desktop/dock.tsx`, `dock-item.tsx`, `src/utils/layout.ts`
