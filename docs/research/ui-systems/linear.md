# Linear

Checked 2026-12-23. "App" values come from files served to the signed-out login page; "site" values from the marketing site. Linear's terms bar customer reverse engineering; decide whether to keep bundle-derived values.

## What it is

A closed product-development tool with its own internal design system: web, Electron desktop, iOS and Android. Redesigned March 2024, refreshed 12 March 2026. The look is dense, neutral and quiet, with one violet accent.

Stack: the app files show StyleX atomic classes and a Vite-style build.

## Theming

- A theme has three inputs: base colour, accent and contrast. They replaced 98 variables per theme. Colours are computed in LCH, so equal lightness looks equal across hues.
- Users can raise contrast for high-contrast themes.
- The generator derives surfaces, text, icons, controls and borders. In the bundle it also derives sub-themes for elevated, menu, sidebar, selected and focus areas, so a component inside one takes its colours from that surface.
- Users choose system, light or dark, a preset for each, or a custom theme, optionally with a separate sidebar theme. Listed presets: Light, Pure Light, Dark, Magic Blue, Classic Dark.
- Other preferences: text size, pointer cursors, underlined links.
- 2026 moved the default greys from cool blue-ish to slightly warmer and less saturated. Tokens were tuned with an in-app tool and exported to Figma.

## Tokens

| Token | Light | Dark | Source |
|---|---|---|---|
| Generator base, LCH | 97.94, 0.5, 282 | 5.52, 0.4, 272 | App bundle; default role inferred |
| Generator accent, LCH | 53, 52.26, 286.91 | 47.92, 59.30, 288.42 | Same |
| Generator contrast | 30 | 27 | Same |
| Sidebar/shell background | #efeff0 | #09090a | App shell |
| Content background | #f9f9fa | #121213 | App shell |
| Border | #e2e2e2 | #212224 | App shell |
| Strong text | #23252a | #fff | App shell |
| --color-bg-primary | #fff | #08090a | Site |
| --color-bg-secondary | #f9f8f9 | #1c1c1f | Site |
| --color-border-primary | #e9e8ea | #23252a | Site |
| --color-text-primary | #282a30 | #f7f8f8 | Site |
| --color-text-tertiary | #6f6e77 | #8a8f98 | Site |
| --color-brand-bg | #7070ff | #5e6ad2 | Site |

Site status hues: red #eb5757, green #27a644, orange #fc7840, yellow #f0bf00.

## Type, shape and density

- App fonts: Inter Variable and Berkeley Mono. The 2024 redesign added Inter Display for headings.
- App sizes (rem): micro .6875, mini .75, small .8125, regular .9375, large 1.125, title3 1.25, title2 1.5, title1 2.25.
- The text-size preference maps to 14, 15, 16, 18 or 20; 16 is default.
- App weights: 300, 450, 500, 600, 700.
- Shell: sidebar 244px, desktop tab strip 40px, control radius 4px by default. Some content blocks use 6 to 12px.
- Site radius scale: 4, 6, 8, 12, 16, 24, 32px; minimum tap size 44px.
- Breakpoints: 640, 768, 1024, 1400, 1800px.
- 2026: fewer separators, softer and rounded borders, fewer and smaller icons, no coloured team-icon backgrounds, compact tabs.

## Motion

App tokens: highlight fade in 0s, fade out .15s; quick .1s, regular .25s, slow .35s. The CSS has named easing curves and reduced-motion rules.

Mobile (2025) uses its own frosted glass, built in SwiftUI on iOS: elements lift on touch and scroll edges blur. It follows Increase Contrast with solid outlines and leaves out refraction to protect legibility.

## Components

No public count or library. Named in posts and docs: sidebar, tabs, app and view headers, side panels, command menu, filters, display options, buttons; list, board, timeline, split and fullscreen layouts; a mobile bottom toolbar that expands and becomes a sidebar on iPad.

For agents, Linear publishes Agent Interaction Guidelines: disclose that it is an agent; give instant feedback; show whether it is thinking, waiting for input, executing or done; let people inspect reasoning and tool calls; stop when asked; keep a human accountable.

## What makes it recognisable

1. Navigation chrome is dimmer than the work, with structure from small surface steps and faint borders.
2. One generator makes every theme, so custom and high-contrast themes stay coherent.

## Worth taking

1. **Derive themes.** Define base, accent and contrast, and compute the custom properties with CSS `oklch()`/`color-mix()` or a small script. Light, dark and high contrast become three inputs each. Write your own formulas.
2. **Surface scopes.** Let sidebar, menu, raised panel and selected row redefine the same properties, so components need no per-context variants. Useful for a multi-pane view.
3. **Dim the chrome.** Put the fleet sidebar a step below the content, and cut separators before adding them. Fits the quiet table.
4. **Instant hover in, short fade out** (0s, .15s) on rows. Dense tables then feel immediate.
5. **Fixed agent states** (thinking, waiting, executing, finished), each with a label, and a named human owner. "Waiting" can drive the attention-first page.

## Avoid

- Copying the palette: violet on near-neutral is Linear's identity.
- Building custom glass on phone. It needed native shader work.
- Very small text (11 to 13px) for status that must be read at a glance.

## Licence

Linear's code, CSS and design are proprietary. The terms (effective 9 June 2026) forbid copying, derivative works and reverse engineering by customers. Learn the ideas and copy no code. Fonts not checked.

## Not found

- Generated app values for text levels, hover, selection, status colours and shadows.
- Contrast ratios, control and row heights, the spacing step.
- Component count and documentation.
- App phone tokens.

## Sources

- https://linear.app/now/how-we-redesigned-the-linear-ui
- https://linear.app/now/behind-the-latest-design-refresh
- https://linear.app/changelog/2026-03-12-ui-refresh
- https://linear.app/now/linear-liquid-glass
- https://linear.app/changelog/2025-10-16-mobile-app-redesign
- https://linear.app/changelog/2020-12-04-themes
- https://linear.app/docs/account-preferences
- https://linear.app/developers/aig
- https://linear.app/terms
- App shell: https://linear.app/login
- App CSS: https://static.linear.app/client/assets/style-6e-muYlA.css
- App bundles: https://static.linear.app/client/assets/startup-root.CoND3YMe.js
- https://static.linear.app/client/assets/startup-entry.D2XgsbK0.js
- Site CSS: stylesheets linked from https://linear.app/
