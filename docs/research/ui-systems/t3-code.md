# T3 Code

## What it is
A web, desktop and phone interface for driving coding agents. Latest release v0.1.17 (2026-12-19); values below come from `main` at 87e66f07 (2026-12-22). Quiet and compact: zinc neutrals, one blue, true-black dark sidebar.

## Theming
- Web and desktop: React, Tailwind 4 with CSS variables, Base UI, shadcn config in the `base-mira` style (zinc, Lucide). Phone: Expo and React Native with Uniwind.
- A theme is a flat list of named colour roles (canvas, surface, text, accent, message, sidebar, terminal, search match and more), with optional light/dark variants, syntax colours, custom CSS and background image.
- Built-ins: `t3-chat`, `grove`, `ocean`, `ember`, `iris`. Users pick light, dark or system, and can pair a different theme with each mode.
- Users can edit themes, import VS Code themes and export JSON. A server can publish "environment themes"; a short file (canvas, accent, a few overrides) is enough and the rest is generated.
- Custom CSS targets `data-slot` attributes; external loading is blocked.
- A contrast setting re-mixes text and borders toward black or white from three percentages. A forced-colours rule restores focus outlines. No separate high-contrast theme was seen.
- Phone themes are separate.

## Tokens
Web defaults from `index.css` (dark values are the general root; the app sidebar overrides some).

| Token | Light | Dark |
|---|---|---|
| --background | zinc-25 = oklch(99.2% 0 0) | #000 |
| --card / --popover | white | neutral-950 97% + white |
| --foreground | zinc-900 | neutral-100 |
| --muted-foreground | zinc-500 | neutral-400 |
| --primary | oklch(0.488 0.217 264) | oklch(0.571 0.21 264) |
| --border | zinc-200 | white 8% |
| --input | zinc-300 | white 11% |
| --accent (hover) | zinc-100 | white 4% |
| --sidebar | zinc-50 | same as --card (app sidebar: #000) |
| --error | red-500 | red-500 90% + white |
| --warning | amber-500 | amber-500 |
| --success / --info | emerald-500 / blue-500 | same base; lighter foregrounds |

The shared theme file has a second set, `T3_CODE_*_THEME_COLORS` (accent #1b4ed8 light, #346bf1 dark; dark canvas #0a0a0a, not #000). I did not trace where these apply.

## Type, shape and density
- Sans: system font, then Inter Variable. Mono: system mono. Phone: DM Sans. Users can override fonts.
- Extra small steps: 11, 10, 8 and 7 px. Phone scale: 11/14, 12/16, 13/17, 14/19, 16/23, 18/23, 21/28, 26/32, 30/36.
- `--radius` 0.5rem, giving 4, 6, 8 and 12 px; controls use 8 px.
- Controls are larger below the `sm` breakpoint: default button 36 px then 32, small 32 then 28, extra small 28 then 24. Input 34 then 30. Coarse pointers get an invisible 44 px hit area.
- Table head 40 px, table text 12 px. Sidebar 16rem, icon rail 3rem. Top bar 52 px. Chat column 46rem.
- Phone rows: 44 minimum on iOS; 48 control and 56 item on Android. Grouped corners 24 (iOS) and 28 (Android).
- Borders are 1 px; shadows faint, except dialogs. Menus, dialogs and alerts are translucent with 12 px blur (16 dark) and a solid fallback.

## Motion
Panels open instantly by default; the user can set 0-400 ms, and OS reduced motion disables it. Buttons scale to 0.97 when pressed. Theme changes suppress all transitions. Phone constants: adjust 120, enter 200, exit 150 ms. Drawer easing: cubic-bezier(0.32, 0.72, 0, 1).

## Components
62 files in web `components/ui` (some are helpers): button with many sizes, badge, table, kbd, command, menu, combobox, sheet, sidebar, empty, toast, wizard, middle-truncate, qr-code. The phone app has its own larger set with platform-specific iOS and Android files.

## What makes it recognisable
- Each thread row carries one status in a fixed priority order: Pending Approval (amber), Awaiting Input or Needs you (indigo), Guest Request (fuchsia), Connecting/Reconnecting/Offline (grey), Working (sky, pulsing), Failed (red), Plan Ready (violet), Completed (green), with Waiting (grey) in between.
- White or black surfaces, glass layers, a central composer.

## Worth taking
1. **One status resolver.** Return a single label, colour and pulse per host, session or agent, ordered "needs you" first; pulse only for work in progress. This would drive all three directions, especially the one-thing page.
2. **Solve status text for contrast.** Keep the hue, binary-search OKLCH lightness to 4.6:1 against the tinted surface (8% light, 16% dark). This would replace hand-picked status foregrounds.
3. **A contrast slider.** Define borders and text through `color-mix` from base, boost and border-boost variables. One setting covers dim screens without a third theme.
4. **Breakpoint-scaled control sizes plus a 44 px pseudo-element hit area** under `pointer: coarse`, so dense tables stay usable on touch.
5. **Instant panels by default**, with an optional duration variable. This suits a multi-pane control room.

## Avoid
- Very small text (7-10 px).
- Two sources of default colours that disagree, and a sidebar that redefines the same tokens locally.
- Eight or more status hues; the app with one accent should carry rank through order and words, keeping colour for need, fail and work.

## Licence
MIT, "Copyright (c) 2026 T3 Tools Inc." Code and values may be copied or adapted if the copyright and permission notice travel with substantial portions. It grants no explicit right to names or logos.

## Not found
A public design site or written design guidelines; spacing tokens beyond Tailwind's scale; default thread row height; Tailwind's zinc values as hex (the repo only names them); contrast slider range. Nothing was run or viewed on screen.

## Sources
Under https://github.com/pingdotgg/t3code/blob/main/ : `apps/web/src/` (`index.css`, `appearanceContrast.ts`, `components/Sidebar.logic.ts`, `components/ui/`), `apps/web/components.json`, both `package.json` files, `packages/shared/src/` (`themePalettes.ts`, `themeColors.ts`), `apps/mobile/` (`global.css`, `src/lib/designTokens.ts`, `src/components/ui/listMetrics*.ts`), `docs/user/appearance.md`, `LICENSE`.

Release: https://github.com/pingdotgg/t3code/releases/tag/v0.1.17
